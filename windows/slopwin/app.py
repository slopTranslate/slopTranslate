"""slopTranslate for Windows: hold the talk key, say it sloppy, let go, the expert prompt is pasted.

mic (sounddevice) -> Nemotron push-to-talk (on this PC) -> `slop.exe` (packs + one AI call, your key)
-> clipboard + Ctrl+V into the window that was in front when you pressed the key.
"""
import collections
import ctypes
import json
import os
import queue
import subprocess
import sys
import threading
import time
import tkinter as tk
from tkinter import simpledialog

import numpy as np
import sounddevice as sd

from . import config, context, paste
from .asr import RATE, CloudPushToTalk, PushToTalk
from .hotkey import HoldKey
from .pill import Pill

MODES = {"literal": "Unslop", "sharpen": "Cracked", "expand": "Tryhard", "raw": "Raw dictation (no AI)"}
BLOCK = 512                                    # 32 ms
PREROLL_S = 0.3


def log(*a):
    config.APPDATA.mkdir(parents=True, exist_ok=True)
    with open(config.LOG, "a", encoding="utf-8") as f:
        f.write(time.strftime("%H:%M:%S ") + " ".join(str(x) for x in a) + "\n")


class App:
    def __init__(self):
        self.s = config.load()
        self.root = tk.Tk()
        self.root.withdraw()
        self.pill = Pill(self.root)
        self.audio = queue.SimpleQueue()
        self.preroll = collections.deque(maxlen=int(PREROLL_S * RATE / BLOCK) + 1)
        self.recording = False
        self.release_evt = threading.Event()
        self.target = None
        self.ptt = None
        self.busy = False
        self.stream = None
        self.keys = HoldKey(self.s["hotkey"], self.on_press, self.on_release, self.on_cancel)

    # ---------- start ----------
    def run(self):
        if not config.llm_key(self.s) and self.s["mode"] != "raw":
            self.ask_key()
        self.pill.show("note", "slopTranslate: loading speech model…")
        threading.Thread(target=self.load, daemon=True).start()
        threading.Thread(target=self.tray, daemon=True).start()
        self.root.mainloop()

    def load(self):
        t = time.monotonic()
        try:
            if self.s["asr"] == "groq":
                if not config.groq_key():
                    raise RuntimeError(f"no Groq key in {config.GROQ_KEY_FILE}")
                self.ptt = CloudPushToTalk(config.groq_key(), self.s["asr_models"], language=self.s["language"] or None)
            else:
                self.ptt = PushToTalk(self.s["asr_dir"], self.s["asr_threads"])
        except Exception as e:
            log("asr load failed", repr(e))
            self.pill.show("note", f"speech setup failed: {e}", 8000)
            return
        log(f"asr loaded in {time.monotonic() - t:.1f} s")
        threading.Thread(target=self.audio_loop, daemon=True).start()
        self.keys.start()
        key = {"rctrl": "Right Ctrl", "ralt": "Right Alt", "capslock": "Caps Lock"}.get(self.s["hotkey"], self.s["hotkey"].upper())
        self.pill.show("note", f"ready: hold {key}, talk, let go", 2500)

    def ask_key(self):
        key = simpledialog.askstring("slopTranslate", "Paste your Cerebras API key (free at cloud.cerebras.ai).\n"
                                     "It is saved in %USERPROFILE%\\.config\\sloptranslate\\key", show="*", parent=self.root)
        if key and key.strip():
            config.save_key(key)

    # ---------- audio ----------
    def audio_loop(self):
        ctypes.windll.ole32.CoInitializeEx(None, 0)        # WASAPI needs COM on this thread
        def cb(indata, frames, t, status):
            self.audio.put(indata[:, 0].copy())
        self.stream = sd.InputStream(samplerate=RATE, channels=1, dtype="float32", blocksize=BLOCK,
                                     device=self.s["mic"], callback=cb)
        self.stream.start()
        last_ui = 0.0
        while True:
            block = self.audio.get()
            if not self.recording:
                self.preroll.append(block)
                if self.release_evt.is_set():
                    self.release_evt.clear()
                    self.finish()
                continue
            self.pill.set_level(float(np.sqrt(np.mean(block * block))))
            words = self.ptt.feed(block)
            now = time.monotonic()
            if now - last_ui > 0.1:
                self.pill.show("listening", words)
                last_ui = now

    # ---------- key ----------
    def on_press(self):
        if self.busy or self.ptt is None:
            return
        self.target = context.front()
        self.ptt.begin(np.concatenate(list(self.preroll)) if self.preroll else None)
        self.recording = True
        self.pill.show("listening", "")

    def on_release(self):
        if self.recording:
            self.recording = False
            self.release_evt.set()                   # the audio thread finishes, in order with the audio

    def on_cancel(self, reason):
        if self.recording:
            self.recording = False
            self.ptt.cancel()
            if reason == "esc":
                self.pill.show("note", "cancelled", 900)
            else:
                self.pill.hide()

    # ---------- after release ----------
    def finish(self):
        self.busy = True
        if isinstance(self.ptt, CloudPushToTalk):
            audio = self.ptt.take()
            work = lambda: self.ptt.transcribe(audio)
        else:
            said = self.ptt.finish()
            work = lambda: said
        threading.Thread(target=self.translate, args=(work, self.target), daemon=True).start()

    def translate(self, work, target):
        t0 = time.monotonic()
        mode = self.s["mode"]
        info = {}
        try:
            if isinstance(self.ptt, CloudPushToTalk):
                self.pill.show("thinking", "hearing you…")
            said = work()
            stt_ms = (time.monotonic() - t0) * 1000
            if not said:
                self.pill.show("note", "didn't catch that", 1200)
                return
            out = said
            if mode != "raw":
                self.pill.show("thinking")
                args = [self.s["slop_exe"], "--json", "--no-context", "--mode", mode,
                        "--base-url", self.s["base_url"], "--model", self.s["model"],
                        "--small-model", self.s.get("small_model") or "",
                        "--fallback", ",".join(self.s.get("fallback") or [])] + target.slop_args()
                env = dict(os.environ, SLOP_API_KEY=config.llm_key(self.s))
                p = subprocess.run(args, input=said, capture_output=True, text=True, encoding="utf-8", env=env,
                                   timeout=20, creationflags=subprocess.CREATE_NO_WINDOW)
                if p.returncode == 0:
                    info = json.loads(p.stdout)
                    out = info["prompt"].strip() or said
                else:
                    log("slop failed", p.returncode, p.stderr.strip()[-400:])
                    info = {"error": p.stderr.strip().splitlines()[-1] if p.stderr.strip() else "error"}
            ok = paste.paste(out, target.hwnd)
            ms = (time.monotonic() - t0) * 1000
            terms = info.get("terms_added") or []
            if not ok:
                self.pill.show("note", "couldn't open the clipboard", 2500)
            elif "error" in info:
                self.pill.show("note", "AI failed, pasted your words: " + info["error"][:80], 3500)
            else:
                self.pill.show("done", ("  ".join("+ " + t for t in terms[:4])) or f"pasted · {ms / 1000:.1f} s", 1800)
            info["stt_ms"] = round(stt_ms)
            info["stt_model"] = getattr(self.ptt, "used", None)
            self.history(said, out, target, info, ms)
        except Exception as e:
            log("translate error", repr(e))
            if "said" in locals() and said:
                paste.paste(said, target.hwnd)
                self.pill.show("note", "error, pasted your words", 2500)
            else:
                self.pill.show("note", f"speech failed: {str(e)[:60]}", 3000)
        finally:
            self.busy = False

    def history(self, said, out, target, info, ms):
        row = {"t": time.strftime("%Y-%m-%d %H:%M:%S"), "app": target.exe, "title": target.title[:120], "mode": self.s["mode"],
               "said": said, "prompt": out, "domains": info.get("domains"), "terms": info.get("terms_added"),
               "stt_ms": info.get("stt_ms"), "stt_model": info.get("stt_model"), "model": info.get("model"), "route": info.get("route"), "first_token_ms": info.get("first_token_ms"), "total_ms": round(ms), "error": info.get("error")}
        with open(config.APPDATA / "history.jsonl", "a", encoding="utf-8") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")

    # ---------- tray ----------
    def tray(self):
        import pystray
        from PIL import Image, ImageDraw
        img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
        d = ImageDraw.Draw(img)
        d.rounded_rectangle((4, 18, 60, 46), radius=14, fill=(11, 11, 12, 255), outline=(244, 244, 245, 255), width=3)
        for i, hgt in enumerate((6, 12, 8, 4)):
            x = 20 + i * 7
            d.rectangle((x, 32 - hgt, x + 3, 32 + hgt), fill=(244, 244, 245, 255))

        def set_mode(m):
            def f(icon, item):
                self.s["mode"] = m
                config.save(self.s)
            return f

        def checked(m):
            return lambda item: self.s["mode"] == m

        menu = pystray.Menu(
            *[pystray.MenuItem(label, set_mode(m), checked=checked(m), radio=True) for m, label in MODES.items()],
            pystray.Menu.SEPARATOR,
            pystray.MenuItem("Set API key…", lambda: self.root.after(0, self.ask_key)),
            pystray.MenuItem("Open history", lambda: subprocess.Popen(["notepad", str(config.APPDATA / "history.jsonl")])),
            pystray.MenuItem("Quit", lambda icon: (icon.stop(), self.root.after(0, self.quit))),
        )
        pystray.Icon("slopTranslate", img, "slopTranslate: hold the talk key and speak", menu).run()

    def quit(self):
        self.keys.stop()
        if self.stream:
            self.stream.stop()
        self.root.destroy()


def main():
    ctypes.windll.shcore.SetProcessDpiAwareness(1)
    mutex = ctypes.windll.kernel32.CreateMutexW(None, False, "Local\\slopTranslateWin")
    if ctypes.windll.kernel32.GetLastError() == 183:     # ERROR_ALREADY_EXISTS
        sys.exit(0)
    App().run()
    del mutex


if __name__ == "__main__":
    main()
