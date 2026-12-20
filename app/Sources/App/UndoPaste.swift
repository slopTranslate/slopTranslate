import AppKit
import ApplicationServices
import Carbon.HIToolbox

/// Fn+Z within 10 s of a paste: swap the pasted prompt for the user's own cleaned words.
///
/// How, most reliable first:
/// 1. AX select-back (native text views, browser fields): read the focused field's value and caret; if the text right
///    before the caret is exactly what we pasted, select that range and paste the raw words over it. Verified, exact.
/// 2. Cmd+Z then paste (Electron editors like Cursor/VS Code, Slack, most apps): a paste is one undo step, and any
///    key the user typed since the paste disarms the undo, so Cmd+Z can only take back our paste.
/// 3. Terminals have no undo for typed input and backspacing is unsafe (TUIs collapse pastes), so the raw words go
///    to the clipboard and the pill says so.
@MainActor
final class UndoPaste {
    struct Armed { var pasted: String; var raw: String; var pid: pid_t; var bundleID: String?; var at: Date }
    enum Outcome: Equatable { case none, replacedViaAX, replacedViaUndo, copiedRaw, failed(String) }

    static let window: TimeInterval = 10
    private(set) var armed: Armed?
    /// Our own Cmd+V / Cmd+Z come back through the event tap; ignore keys for this long after we send them.
    private var quietUntil = Date.distantPast

    func arm(pasted: String, raw: String, app: NSRunningApplication?) {
        guard !raw.isEmpty, raw != pasted, let app else { armed = nil; return }
        armed = Armed(pasted: pasted, raw: raw, pid: app.processIdentifier, bundleID: app.bundleIdentifier, at: Date())
        quietUntil = Date().addingTimeInterval(0.35)
    }

    /// A paste that is already the user's own words (route as_said): nothing to go back to, and an older paste
    /// is no longer the last edit either.
    func disarm() { armed = nil }

    /// Any real key the user types after the paste: the paste is no longer the last edit.
    func userTyped() {
        guard Date() > quietUntil else { return }
        armed = nil
    }

    var isArmed: Bool { armed.map { Date().timeIntervalSince($0.at) <= Self.window } ?? false }

    func perform() async -> Outcome {
        guard let a = armed, isArmed else { armed = nil; return .none }
        armed = nil
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == a.pid else { return .none }
        quietUntil = Date().addingTimeInterval(0.8)

        if let el = FocusInspector.focusedElement(), Self.selectBack(el, pasted: a.pasted) {
            return Self.paste(a.raw, ok: .replacedViaAX)
        }
        if Self.isTerminal(a.bundleID) {
            let pb = NSPasteboard.general
            pb.clearContents()
            pb.setString(a.raw, forType: .string)
            return .copiedRaw
        }
        guard Self.postKey(Self.keyCode(for: "z") ?? kVK_ANSI_Z, flags: .maskCommand) else { return .failed("Couldn't send ⌘Z") }
        try? await Task.sleep(for: .milliseconds(120))  // let the app apply the undo before the paste lands
        return Self.paste(a.raw, ok: .replacedViaUndo)
    }

    private static func paste(_ text: String, ok: Outcome) -> Outcome {
        switch Inserter.insert(text) {
        case .pasted: ok
        case .copiedOnly: .copiedRaw
        case .secureField: .failed("Password field")
        case .failed(let why): .failed(why)
        }
    }

    // MARK: - AX select-back

    /// Pure core of step 1 (unit-tested): the UTF-16 range of `pasted` ending at the caret, if the field holds it there.
    nonisolated static func rangeBeforeCaret(value: String, caret: Int, selectionLength: Int, pasted: String) -> NSRange? {
        let v = value as NSString, p = pasted as NSString
        guard selectionLength == 0, p.length > 0, caret >= p.length, caret <= v.length else { return nil }
        let r = NSRange(location: caret - p.length, length: p.length)
        return v.substring(with: r) == pasted ? r : nil
    }

    private static func selectBack(_ el: AXUIElement, pasted: String) -> Bool {
        guard let value = AX.string(el, kAXValueAttribute) else { return false }
        var ref: CFTypeRef?
        guard AXUIElementCopyAttributeValue(el, kAXSelectedTextRangeAttribute as CFString, &ref) == .success,
              let axv = ref, CFGetTypeID(axv) == AXValueGetTypeID() else { return false }
        var sel = CFRange()
        guard AXValueGetValue(axv as! AXValue, .cfRange, &sel),
              let r = rangeBeforeCaret(value: value, caret: sel.location, selectionLength: sel.length, pasted: pasted) else { return false }
        var cf = CFRange(location: r.location, length: r.length)
        guard let newSel = AXValueCreate(.cfRange, &cf),
              AXUIElementSetAttributeValue(el, kAXSelectedTextRangeAttribute as CFString, newSel) == .success else { return false }
        // Read back: some fields accept the call and ignore it.
        var check: CFTypeRef?
        var got = CFRange()
        guard AXUIElementCopyAttributeValue(el, kAXSelectedTextRangeAttribute as CFString, &check) == .success, let c = check,
              CFGetTypeID(c) == AXValueGetTypeID(), AXValueGetValue(c as! AXValue, .cfRange, &got) else { return false }
        return got.location == r.location && got.length == r.length
    }

    nonisolated static let terminals: Set<String> = [
        "com.apple.terminal", "com.googlecode.iterm2", "com.mitchellh.ghostty", "dev.warp.warp-stable", "net.kovidgoyal.kitty",
        "io.alacritty", "org.alacritty", "com.github.wez.wezterm", "co.zeit.hyper", "org.tabby",
    ]
    nonisolated static func isTerminal(_ bundleID: String?) -> Bool { bundleID.map { terminals.contains($0.lowercased()) } ?? false }

    // MARK: - Keys

    private static func postKey(_ code: Int, flags: CGEventFlags) -> Bool {
        let src = CGEventSource(stateID: .combinedSessionState)
        guard let down = CGEvent(keyboardEventSource: src, virtualKey: CGKeyCode(code), keyDown: true),
              let up = CGEvent(keyboardEventSource: src, virtualKey: CGKeyCode(code), keyDown: false) else { return false }
        down.flags = flags
        up.flags = flags
        down.post(tap: .cghidEventTap)
        up.post(tap: .cghidEventTap)
        return true
    }

    /// The physical key that types `char` in the current layout (QWERTZ puts "z" elsewhere).
    nonisolated static func keyCode(for char: Character) -> Int? {
        guard let scalar = char.unicodeScalars.first, let source = TISCopyCurrentKeyboardLayoutInputSource()?.takeRetainedValue(),
              let ptr = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) else { return nil }
        let data = Unmanaged<CFData>.fromOpaque(ptr).takeUnretainedValue() as Data
        return data.withUnsafeBytes { raw -> Int? in
            guard let layout = raw.baseAddress?.assumingMemoryBound(to: UCKeyboardLayout.self) else { return nil }
            for code in 0..<128 {
                var dead: UInt32 = 0, len = 0
                var chars = [UniChar](repeating: 0, count: 4)
                let err = UCKeyTranslate(layout, UInt16(code), UInt16(kUCKeyActionDown), 0, UInt32(LMGetKbdType()),
                                         OptionBits(kUCKeyTranslateNoDeadKeysBit), &dead, 4, &len, &chars)
                if err == noErr, len == 1, chars[0] == UniChar(scalar.value) { return code }
            }
            return nil
        }
    }
}
