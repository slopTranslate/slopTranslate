"""Which app is in front, as the engine understands it (macOS bundle ids and URL hosts in the packs).

Windows has no bundle ids, so the exe name maps to the Mac id of the same app. Browsers give no URL
without UI Automation, so the tab title picks the site (titles end in " - Google Chrome" and so on).
"""
import ctypes
from ctypes import wintypes
from dataclasses import dataclass
from pathlib import Path

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

# exe (lower case) -> (app name for the model, bundle id the packs know)
EXE = {
    "cursor.exe": ("Cursor", "com.todesktop.230313mzl4w4u92"),
    "code.exe": ("Visual Studio Code", "com.microsoft.VSCode"),
    "code - insiders.exe": ("Visual Studio Code Insiders", "com.microsoft.VSCodeInsiders"),
    "windsurf.exe": ("Windsurf", "com.exafunction.windsurf"),
    "zed.exe": ("Zed", "dev.zed.Zed"),
    "antigravity.exe": ("Antigravity", "com.microsoft.VSCode"),
    "windowsterminal.exe": ("Windows Terminal", "com.apple.Terminal"),
    "wt.exe": ("Windows Terminal", "com.apple.Terminal"),
    "powershell.exe": ("PowerShell", "com.apple.Terminal"),
    "pwsh.exe": ("PowerShell", "com.apple.Terminal"),
    "cmd.exe": ("Command Prompt", "com.apple.Terminal"),
    "wezterm-gui.exe": ("WezTerm", "com.github.wez.wezterm"),
    "alacritty.exe": ("Alacritty", "org.alacritty"),
    "robloxstudiobeta.exe": ("Roblox Studio", "com.roblox.robloxstudio"),
    "unity.exe": ("Unity", "com.unity3d.unityeditor5.x"),
    "godot.exe": ("Godot", "org.godotengine.godot"),
    "unrealeditor.exe": ("Unreal Editor", "com.epicgames.unrealeditor"),
    "claude.exe": ("Claude", "com.anthropic.claudefordesktop"),
    "chatgpt.exe": ("ChatGPT", "com.openai.chat"),
    "codex.exe": ("Codex", "com.openai.codex"),
    "slack.exe": ("Slack", "com.tinyspeck.slackmacgap"),
    "outlook.exe": ("Outlook", "com.microsoft.outlook"),
    "olk.exe": ("Outlook", "com.microsoft.outlook"),
    "figma.exe": ("Figma", "com.figma.desktop"),
    "notion.exe": ("Notion", "notion.so"),
    "obsidian.exe": ("Obsidian", "md.obsidian"),
}
BROWSERS = {"chrome.exe": "Google Chrome", "msedge.exe": "Microsoft Edge", "brave.exe": "Brave",
            "firefox.exe": "Firefox", "arc.exe": "Arc", "opera.exe": "Opera", "vivaldi.exe": "Vivaldi"}
# tab title words -> URL the packs route on (first match wins, so specific before general)
TITLES = [
    ("midjourney", "https://www.midjourney.com/imagine"), ("suno", "https://suno.com/create"),
    ("udio", "https://www.udio.com"), ("flow", "https://labs.google/fx/tools/flow"),
    ("runway", "https://app.runwayml.com"), ("kling", "https://klingai.com"), ("higgsfield", "https://higgsfield.ai"),
    ("ideogram", "https://ideogram.ai"), ("krea", "https://krea.ai"), ("leonardo", "https://leonardo.ai"),
    ("chatgpt", "https://chatgpt.com/"), ("claude", "https://claude.ai/new"), ("gemini", "https://gemini.google.com"),
    ("ai studio", "https://aistudio.google.com"), ("perplexity", "https://perplexity.ai"), ("grok", "https://grok.com"),
    ("lovable", "https://lovable.dev"), ("bolt", "https://bolt.new"), ("v0", "https://v0.app"),
    ("replit", "https://replit.com"), ("github", "https://github.com"), ("figma", "https://figma.com"),
    ("gmail", "https://mail.google.com"), ("outlook", "https://outlook.office.com"), ("notion", "https://notion.so"),
    ("google docs", "https://docs.google.com"), ("slack", "https://app.slack.com"),
]


@dataclass
class Front:
    hwnd: int
    exe: str
    title: str

    def slop_args(self):
        """Arguments for `slop` that describe this app."""
        args = ["--window", self.title] if self.title else []
        if self.exe in EXE:
            name, bundle = EXE[self.exe]
            return args + ["--app", bundle]
        if self.exe in BROWSERS:
            t = self.title.lower()
            for word, url in TITLES:
                if word in t:
                    return args + ["--app", url]
            return args + ["--app", "com.google.Chrome"]
        return args + ["--app", self.exe or "unknown"]


def _exe_of(hwnd):
    pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    h = kernel32.OpenProcess(0x1000, False, pid.value)           # PROCESS_QUERY_LIMITED_INFORMATION
    if not h:
        return ""
    try:
        buf, size = ctypes.create_unicode_buffer(1024), wintypes.DWORD(1024)
        ok = kernel32.QueryFullProcessImageNameW(h, 0, buf, ctypes.byref(size))
        return Path(buf.value).name.lower() if ok else ""
    finally:
        kernel32.CloseHandle(h)


def front():
    hwnd = user32.GetForegroundWindow()
    n = user32.GetWindowTextLengthW(hwnd)
    buf = ctypes.create_unicode_buffer(n + 1)
    user32.GetWindowTextW(hwnd, buf, n + 1)
    return Front(hwnd, _exe_of(hwnd), buf.value)
