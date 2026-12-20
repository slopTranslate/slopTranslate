"""Paste text into the window that was in front: clipboard + Ctrl+V, then give the old clipboard back.

Our text is marked so Windows clipboard history (Win+V) and cloud clipboard skip it.
Only text is restored: if the clipboard held an image or files, that is replaced by the pasted prompt.
"""
import ctypes
import time
from ctypes import wintypes

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
kernel32.GlobalAlloc.restype = wintypes.HGLOBAL
kernel32.GlobalLock.restype = ctypes.c_void_p
kernel32.GlobalLock.argtypes = [wintypes.HGLOBAL]
kernel32.GlobalUnlock.argtypes = [wintypes.HGLOBAL]
user32.GetClipboardData.restype = wintypes.HANDLE
user32.SetClipboardData.restype = wintypes.HANDLE
user32.SetClipboardData.argtypes = [wintypes.UINT, wintypes.HANDLE]

CF_UNICODETEXT = 13
GMEM_MOVEABLE = 0x0002
EXCLUDE = [user32.RegisterClipboardFormatW(n) for n in (
    "ExcludeClipboardContentFromMonitorProcessing", "CanIncludeInClipboardHistory", "CanUploadToCloudClipboard")]

INPUT_KEYBOARD, KEYEVENTF_KEYUP = 1, 0x0002
VK_CONTROL, VK_V = 0x11, 0x56
VK_UP_MODS = (0x10, 0x11, 0x12, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5)


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [("wVk", wintypes.WORD), ("wScan", wintypes.WORD), ("dwFlags", wintypes.DWORD),
                ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]


class INPUT(ctypes.Structure):
    class _U(ctypes.Union):
        _fields_ = [("ki", KEYBDINPUT), ("pad", ctypes.c_byte * 32)]
    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", _U)]


def _open():
    for _ in range(20):                      # another app may hold the clipboard for a moment
        if user32.OpenClipboard(None):
            return True
        time.sleep(0.02)
    return False


def _global(data: bytes):
    h = kernel32.GlobalAlloc(GMEM_MOVEABLE, len(data))
    p = kernel32.GlobalLock(h)
    ctypes.memmove(p, data, len(data))
    kernel32.GlobalUnlock(h)
    return h


def get_text():
    if not _open():
        return None
    try:
        h = user32.GetClipboardData(CF_UNICODETEXT)
        if not h:
            return None
        p = kernel32.GlobalLock(h)
        try:
            return ctypes.wstring_at(p)
        finally:
            kernel32.GlobalUnlock(h)
    finally:
        user32.CloseClipboard()


def set_text(text, private=True):
    if not _open():
        return False
    try:
        user32.EmptyClipboard()
        user32.SetClipboardData(CF_UNICODETEXT, _global((text + "\0").encode("utf-16-le")))
        if private:
            user32.SetClipboardData(EXCLUDE[0], _global(b"\0\0\0\0"))
            user32.SetClipboardData(EXCLUDE[1], _global(b"\0\0\0\0"))
            user32.SetClipboardData(EXCLUDE[2], _global(b"\0\0\0\0"))
        return True
    finally:
        user32.CloseClipboard()


def _keys(*events):
    arr = (INPUT * len(events))()
    for i, (vk, up) in enumerate(events):
        arr[i].type = INPUT_KEYBOARD
        arr[i].ki = KEYBDINPUT(vk, 0, KEYEVENTF_KEYUP if up else 0, 0, 0)
    user32.SendInput(len(events), arr, ctypes.sizeof(INPUT))


def paste(text, hwnd=None, restore=True):
    """Put text into the front window. Returns False when it could not get the clipboard."""
    old = get_text() if restore else None
    if not set_text(text):
        return False
    if hwnd and user32.GetForegroundWindow() != hwnd:
        user32.SetForegroundWindow(hwnd)
        time.sleep(0.05)
    # release any modifier still down (the talk key is Ctrl or Alt), then Ctrl+V
    _keys(*[(vk, True) for vk in VK_UP_MODS if user32.GetAsyncKeyState(vk) & 0x8000])
    _keys((VK_CONTROL, False), (VK_V, False), (VK_V, True), (VK_CONTROL, True))
    if restore and old is not None:
        time.sleep(0.4)                      # the target app reads the clipboard after Ctrl+V arrives
        set_text(old, private=False)
    return True
