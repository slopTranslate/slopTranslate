"""Hold-to-talk key with a low-level keyboard hook (no admin needed).

press -> on_press(); release after >= MIN_HOLD -> on_release(); a short tap, Esc while held, or any other key
pressed while held (Ctrl+C with the right Ctrl, say) -> on_cancel(reason). Esc is swallowed only while talking.
Callbacks run on the hook thread: keep them short (hand work to another thread).
"""
import ctypes
import threading
import time
from ctypes import wintypes

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_QUIT = 13, 0x100, 0x101, 0x104, 0x105, 0x12
LLKHF_INJECTED = 0x10
VK_ESCAPE = 0x1B
KEYS = {"rctrl": 0xA3, "ralt": 0xA5, "capslock": 0x14, **{f"f{n}": 0x7C + n - 13 for n in range(13, 25)}}
MIN_HOLD = 0.25


class KBDLLHOOKSTRUCT(ctypes.Structure):
    _fields_ = [("vkCode", wintypes.DWORD), ("scanCode", wintypes.DWORD), ("flags", wintypes.DWORD),
                ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]


HOOKPROC = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, ctypes.c_int, wintypes.WPARAM, wintypes.LPARAM)
user32.SetWindowsHookExW.restype = wintypes.HHOOK
user32.SetWindowsHookExW.argtypes = [ctypes.c_int, HOOKPROC, wintypes.HINSTANCE, wintypes.DWORD]
user32.CallNextHookEx.argtypes = [wintypes.HHOOK, ctypes.c_int, wintypes.WPARAM, wintypes.LPARAM]
user32.CallNextHookEx.restype = ctypes.c_ssize_t


class HoldKey:
    def __init__(self, key, on_press, on_release, on_cancel):
        self.vk = KEYS.get(key, KEYS["rctrl"])
        self.on_press, self.on_release, self.on_cancel = on_press, on_release, on_cancel
        self.down_at = None
        self.dead = False                  # another key went down during this hold: ignore its release
        self.thread_id = None
        self._proc = HOOKPROC(self._hook)  # keep a reference, or the callback is collected
        self.enabled = True

    def start(self):
        t = threading.Thread(target=self._loop, name="hotkey", daemon=True)
        t.start()

    def stop(self):
        if self.thread_id:
            user32.PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0)

    def _loop(self):
        self.thread_id = kernel32.GetCurrentThreadId()
        hook = user32.SetWindowsHookExW(WH_KEYBOARD_LL, self._proc, None, 0)
        msg = wintypes.MSG()
        while user32.GetMessageW(ctypes.byref(msg), None, 0, 0) > 0:
            pass
        user32.UnhookWindowsHookEx(hook)

    def _hook(self, code, wparam, lparam):
        if code == 0 and self.enabled:
            k = ctypes.cast(lparam, ctypes.POINTER(KBDLLHOOKSTRUCT)).contents
            if not k.flags & LLKHF_INJECTED:
                down = wparam in (WM_KEYDOWN, WM_SYSKEYDOWN)
                up = wparam in (WM_KEYUP, WM_SYSKEYUP)
                if k.vkCode == self.vk:
                    if down and self.down_at is None:
                        self.down_at, self.dead = time.monotonic(), False
                        self._safe(self.on_press)
                    elif up and self.down_at is not None:
                        held, self.down_at = time.monotonic() - self.down_at, None
                        if not self.dead:
                            if held >= MIN_HOLD:
                                self._safe(self.on_release)
                            else:
                                self._safe(self.on_cancel, "tap")
                elif down and self.down_at is not None and not self.dead:
                    self.dead = True
                    self._safe(self.on_cancel, "esc" if k.vkCode == VK_ESCAPE else "combo")
                    if k.vkCode == VK_ESCAPE:
                        return 1           # Esc cancels the dictation; the app in front never sees it
        return user32.CallNextHookEx(None, code, wparam, lparam)

    @staticmethod
    def _safe(fn, *a):
        try:
            fn(*a)
        except Exception:                  # an exception inside a hook proc would kill the hook
            import traceback
            traceback.print_exc()
