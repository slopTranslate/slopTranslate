# slopTranslate for Windows

Hold **Right Ctrl**, say it sloppy, let go: the prompt is pasted into the window in front
(Claude Code, Cursor, VS Code, Windows Terminal, ChatGPT / Midjourney / Suno in the browser, Slack...).

- Speech to text: Groq `whisper-large-v3-turbo` (cloud, nothing heavy runs on the PC). `"asr": "local"` uses
  the on-device Nemotron model instead (slow on a throttled laptop CPU).
- Prompt: the same Rust engine and packs as the Mac app (`engine/target/release/slop.exe`), model
  `openai/gpt-oss-120b` on Groq by default (any OpenAI-compatible `base_url` + `model` works).
- Keys: Groq key in `%USERPROFILE%\.config\sloptranslate\groq_key`; for another provider put its key in
  `%USERPROFILE%\.config\sloptranslate\key`.
- Tray icon: Unslop / Cracked / Tryhard / Raw dictation, API key, history, Quit.
- While holding: **Esc** cancels; pressing any other key cancels too (so Ctrl+C with Right Ctrl still works).
- Every press is logged to `%APPDATA%\slopTranslate\history.jsonl` (what you said, the prompt, timings),
  settings in `%APPDATA%\slopTranslate\settings.json`.
- The pasted prompt is kept out of Win+V clipboard history, and your previous clipboard text comes back.

Setup: `cd engine; cargo build --release` (Rust, GNU toolchain is fine), then `powershell -File windows\setup.ps1`.
Run: Start menu > slopTranslate, or `windows\start.bat`.
