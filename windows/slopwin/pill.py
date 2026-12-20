"""The pill: a small black overlay at the bottom centre that never takes focus.

Tk runs on the main thread; other threads call show()/hide() which queue work for it.
States: listening (level + live words), thinking, done ("+ terms" flash), note (a message).
"""
import ctypes
import queue
import tkinter as tk
import tkinter.font as tkfont

user32 = ctypes.WinDLL("user32")
GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST = -20, 0x08000000, 0x80, 0x8
SWP = 0x0001 | 0x0002 | 0x0010 | 0x0040        # NOSIZE | NOMOVE | NOACTIVATE | SHOWWINDOW
KEY = "#010203"                                # transparent colour around the rounded pill
BG, FG, DIM = "#0b0b0c", "#f4f4f5", "#8a8a90"


class Pill:
    def __init__(self, root):
        self.root, self.q, self.hide_job, self.level, self.tick = root, queue.SimpleQueue(), None, 0.0, 0
        self.scale = root.winfo_fpixels("1i") / 96
        self.win = tk.Toplevel(root)
        self.win.overrideredirect(True)
        self.win.attributes("-topmost", True, "-transparentcolor", KEY)
        self.win.configure(bg=KEY)
        self.c = tk.Canvas(self.win, bg=KEY, highlightthickness=0, bd=0)
        self.c.pack()
        self.font = tkfont.Font(family="Segoe UI", size=10)
        self.small = tkfont.Font(family="Segoe UI", size=9)
        fg = user32.GetForegroundWindow()
        self.win.attributes("-alpha", 0.0)
        self.win.geometry("10x10-3000-3000")
        self.win.update_idletasks()
        hwnd = user32.GetParent(self.win.winfo_id())
        user32.SetWindowLongW(hwnd, GWL_EXSTYLE, user32.GetWindowLongW(hwnd, GWL_EXSTYLE) | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST)
        self.hwnd = hwnd
        self.win.update()
        user32.SetForegroundWindow(fg)         # Tk activates new toplevels: give focus back
        self.shown = False                     # hidden = fully transparent, never withdrawn (that re-activates)
        self.state, self.text = None, ""
        root.after(30, self._pump)

    # ---- thread-safe API ----
    def show(self, state, text="", hold_ms=None):
        self.q.put(("show", state, text, hold_ms))

    def set_level(self, rms):
        self.level = max(self.level * 0.6, min(1.0, rms * 12))

    def hide(self):
        self.q.put(("hide",))

    # ---- Tk thread ----
    def _pump(self):
        try:
            while True:
                item = self.q.get_nowait()
                if item[0] == "hide":
                    self.state, self.shown = None, False
                    self.win.attributes("-alpha", 0.0)
                    self.win.geometry("10x10-3000-3000")   # off screen, so it can't catch clicks
                else:
                    self._show(*item[1:])
        except queue.Empty:
            pass
        if self.state in ("listening", "thinking"):
            self.tick += 1
            self._draw()
        self.root.after(33, self._pump)

    def _show(self, state, text, hold_ms):
        self.state, self.text = state, text
        if self.hide_job:
            self.root.after_cancel(self.hide_job)
            self.hide_job = None
        self._draw()
        if hold_ms:
            self.hide_job = self.root.after(hold_ms, self.hide)

    def _draw(self):
        s = self.scale
        text = self.text
        if self.state == "thinking":
            text = text or "thinking" + "." * (1 + self.tick // 8 % 3)
        if self.state == "listening":
            text = text[-70:] if text else "listening"
        font = self.font if self.state != "done" else self.small
        h = int(40 * s)
        lead = int(46 * s) if self.state == "listening" else int(18 * s)
        w = max(int(120 * s), min(int(640 * s), lead + font.measure(text) + int(22 * s)))
        c = self.c
        c.delete("all")
        c.configure(width=w, height=h)
        r = h // 2
        c.create_oval(0, 0, h, h, fill=BG, outline=BG)
        c.create_oval(w - h, 0, w, h, fill=BG, outline=BG)
        c.create_rectangle(r, 0, w - r, h, fill=BG, outline=BG)
        if self.state == "listening":
            for i in range(4):                       # four level bars
                amp = self.level * (0.55 + 0.45 * ((i * 7 + self.tick) % 5) / 4)
                bh = max(3 * s, amp * 18 * s)
                x = int(16 * s + i * 6 * s)
                c.create_rectangle(x, h / 2 - bh / 2, x + 3 * s, h / 2 + bh / 2, fill=FG, outline=FG)
            self.level *= 0.85
        colour = DIM if self.state in ("thinking",) or (self.state == "listening" and not self.text) else FG
        c.create_text(lead, h // 2, text=text, anchor="w", fill=colour, font=font)
        sw, sh = user32.GetSystemMetrics(0), user32.GetSystemMetrics(1)
        self.win.geometry(f"{w}x{h}+{(sw - w) // 2}+{sh - h - int(70 * s)}")
        if not self.shown:
            self.shown = True
            self.win.attributes("-alpha", 0.96)
            user32.SetWindowPos(self.hwnd, -1, 0, 0, 0, 0, SWP)   # HWND_TOPMOST, never activate
