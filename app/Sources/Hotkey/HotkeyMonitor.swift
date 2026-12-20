import AppKit
import Carbon.HIToolbox

/// Push-to-talk via a CGEventTap. Hold Fn (or Right Option) to talk; add Ctrl for raw dictation; Esc cancels.
/// Fn events are swallowed so the system emoji picker / input-source switch never fires during dictation;
/// a quick tap (< minHold) is re-posted so the user's normal Fn tap behaviour keeps working.
/// Fn+Z (while an undo is armed) swaps the last pasted prompt back to the user's own words.
final class HotkeyMonitor {
    enum Event { case down, up(raw: Bool), cancel, tap, undo }

    var onEvent: ((Event) -> Void)?
    /// True while the controller is recording or processing, so Esc can cancel it.
    var isBusy: () -> Bool = { false }
    var choice: HotkeyChoice = .fn
    /// True for ~10 s after a paste: Fn+Z then means "back to my words" instead of cancelling.
    var canUndo: () -> Bool = { false }
    /// Every other key the user types (disarms the undo, so Cmd+Z can only ever take back our own paste).
    var onOtherKey: (() -> Void)?
    /// The key that types "z" in the current layout, looked up once at start.
    private var undoKey = kVK_ANSI_Z

    private var tap: CFMachPort?
    private var held = false
    private var rawSeen = false
    private var downAt = Date.distantPast
    private let minHold: TimeInterval = 0.25
    private static let synthetic: Int64 = 0x510F

    var isActive: Bool { tap.map { CGEvent.tapIsEnabled(tap: $0) } ?? false }

    /// Active tap on Accessibility trust alone (no Input Monitoring). Returns false until Accessibility is granted.
    /// We never call tapCreate before trust: a failing keyboard tap makes macOS show the Input Monitoring prompt.
    @discardableResult
    func start() -> Bool {
        if tap != nil { return true }
        guard AXIsProcessTrusted() else { return false }
        undoKey = UndoPaste.keyCode(for: "z") ?? kVK_ANSI_Z
        let mask = (1 << CGEventType.flagsChanged.rawValue) | (1 << CGEventType.keyDown.rawValue)
        let me = Unmanaged.passUnretained(self).toOpaque()
        let callback: CGEventTapCallBack = { _, type, event, info in
            let monitor = Unmanaged<HotkeyMonitor>.fromOpaque(info!).takeUnretainedValue()
            return monitor.handle(type, event)
        }
        for location in [CGEventTapLocation.cghidEventTap, .cgSessionEventTap] {
            if let t = CGEvent.tapCreate(tap: location, place: .headInsertEventTap, options: .defaultTap,
                                         eventsOfInterest: CGEventMask(mask), callback: callback, userInfo: me) {
                tap = t
                Log.info("event tap active at \(location == .cghidEventTap ? "hid" : "session") level")
                let source = CFMachPortCreateRunLoopSource(nil, t, 0)
                CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
                CGEvent.tapEnable(tap: t, enable: true)
                return true
            }
        }
        return false
    }

    private func handle(_ type: CGEventType, _ event: CGEvent) -> Unmanaged<CGEvent>? {
        let pass = Unmanaged.passUnretained(event)
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
            return pass
        }
        if event.getIntegerValueField(.eventSourceUserData) == Self.synthetic { return pass }
        let code = Int(event.getIntegerValueField(.keyboardEventKeycode))

        if type == .keyDown {
            if code == kVK_Escape, held || isBusy() {
                held = false
                onEvent?(.cancel)
                return nil
            }
            if held, code == undoKey, canUndo() {
                held = false
                onEvent?(.undo)
                return nil
            }
            if !held { onOtherKey?() }
            if held {  // Fn+arrow, Option+letter...: the user meant a shortcut, not dictation
                held = false
                onEvent?(.cancel)
            }
            return pass
        }

        // flagsChanged
        let flags = event.flags
        if held, flags.contains(.maskControl) { rawSeen = true }
        let (keyCode, flag): (Int, CGEventFlags) = choice == .fn ? (kVK_Function, .maskSecondaryFn) : (kVK_RightOption, .maskAlternate)
        guard code == keyCode else { return pass }
        let down = flags.contains(flag)
        if down, !held {
            held = true
            rawSeen = flags.contains(.maskControl)
            downAt = Date()
            onEvent?(.down)
        } else if !down, held {
            held = false
            if Date().timeIntervalSince(downAt) < minHold {
                onEvent?(.tap)
                if choice == .fn { repostFnTap() }
            } else {
                onEvent?(.up(raw: rawSeen))
            }
        } else if !down, !held {
            return pass  // release after a cancel: let it through so modifier state stays consistent
        }
        return choice == .fn ? nil : pass
    }

    private func repostFnTap() {
        for pressed in [true, false] {
            guard let e = CGEvent(source: nil) else { continue }
            e.type = .flagsChanged
            e.setIntegerValueField(.keyboardEventKeycode, value: Int64(kVK_Function))
            e.setIntegerValueField(.eventSourceUserData, value: Self.synthetic)
            e.flags = pressed ? .maskSecondaryFn : []
            e.post(tap: .cgSessionEventTap)
        }
    }
}
