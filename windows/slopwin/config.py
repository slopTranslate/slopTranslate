"""Paths and settings for the Windows app.

Settings live in %APPDATA%\\slopTranslate\\settings.json. The API key is the engine's own file,
%USERPROFILE%\\.config\\sloptranslate\\key, so the `slop` CLI and this app share it.
"""
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]          # repo root
APPDATA = Path(os.environ.get("APPDATA", Path.home())) / "slopTranslate"
SETTINGS = APPDATA / "settings.json"
LOG = APPDATA / "app.log"
KEY_FILE = Path.home() / ".config" / "sloptranslate" / "key"

DEFAULT_ASR = Path.home() / "Downloads" / "deep echo" / "voice-s2s" / "models" / "asr" / \
    "sherpa-onnx-nemotron-speech-streaming-en-0.6b-160ms-int8-2026-04-25"

DEFAULTS = {
    "mode": "sharpen",            # literal (Unslop) | sharpen (Cracked) | expand (Tryhard)
    "hotkey": "rctrl",            # hold to talk: rctrl | ralt | capslock | f13..f24
    "asr_dir": str(DEFAULT_ASR),
    "slop_exe": str(ROOT / "engine" / "target" / "release" / "slop.exe"),
    "mic": None,                  # sounddevice input name; None = Windows default
    "mic_always_on": True,        # keeps the mic stream open so the first word is never cut
    "asr_threads": 2,
}


def load():
    s = dict(DEFAULTS)
    try:
        s.update(json.loads(SETTINGS.read_text(encoding="utf-8")))
    except (OSError, ValueError):
        pass
    return s


def save(s):
    APPDATA.mkdir(parents=True, exist_ok=True)
    SETTINGS.write_text(json.dumps(s, indent=2), encoding="utf-8")


def has_key():
    if os.environ.get("SLOP_API_KEY", "").strip():
        return True
    try:
        return bool(KEY_FILE.read_text(encoding="utf-8").strip())
    except OSError:
        return False


def save_key(key):
    KEY_FILE.parent.mkdir(parents=True, exist_ok=True)
    KEY_FILE.write_text(key.strip() + "\n", encoding="utf-8")
