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
GROQ_KEY_FILE = Path.home() / ".config" / "sloptranslate" / "groq_key"

DEFAULT_ASR = Path.home() / "Downloads" / "deep echo" / "voice-s2s" / "models" / "asr" / \
    "sherpa-onnx-nemotron-speech-streaming-en-0.6b-160ms-int8-2026-04-25"

DEFAULTS = {
    "mode": "sharpen",            # literal (Unslop) | sharpen (Cracked) | expand (Tryhard)
    "hotkey": "rctrl",            # hold to talk: rctrl | ralt | capslock | f13..f24
    "asr": "groq",                # groq (cloud Whisper, nothing heavy on this PC) | local (Nemotron on the CPU)
    "asr_dir": str(DEFAULT_ASR),
    "language": "en",             # Whisper language hint; "" = auto-detect
    # the AI that writes the prompt: any OpenAI-compatible API. Groq runs the model the packs are tuned on.
    "base_url": "https://api.groq.com/openai/v1",
    "model": "openai/gpt-oss-120b",
    # cleanup-only jobs (questions, chat, Unslop mode) go to the small model; its answer must pass the
    # engine's check or the main model redoes it. Rate limits (429) fall through the lists in order.
    "small_model": "openai/gpt-oss-20b",
    "fallback": ["openai/gpt-oss-20b"],
    "asr_models": ["whisper-large-v3-turbo", "whisper-large-v3"],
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


def groq_key():
    try:
        return GROQ_KEY_FILE.read_text(encoding="utf-8").strip()
    except OSError:
        return ""


def llm_key(s):
    """Key for the prompt model: the Groq key when the model runs on Groq, else the engine's key file."""
    if "groq.com" in s.get("base_url", "") and groq_key():
        return groq_key()
    try:
        return KEY_FILE.read_text(encoding="utf-8").strip()
    except OSError:
        return os.environ.get("SLOP_API_KEY", "")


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
