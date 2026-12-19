import ApplicationServices
import AppKit

/// Small typed wrappers over the AXUIElement C API.
enum AX {
    static func value(_ el: AXUIElement, _ attr: String) -> CFTypeRef? {
        var out: CFTypeRef?
        return AXUIElementCopyAttributeValue(el, attr as CFString, &out) == .success ? out : nil
    }
    static func string(_ el: AXUIElement, _ attr: String) -> String? { value(el, attr) as? String }
    static func element(_ el: AXUIElement, _ attr: String) -> AXUIElement? {
        guard let v = value(el, attr), CFGetTypeID(v) == AXUIElementGetTypeID() else { return nil }
        return (v as! AXUIElement)
    }
    static func children(_ el: AXUIElement) -> [AXUIElement] {
        (value(el, kAXChildrenAttribute) as? [AXUIElement]) ?? []
    }
    static func url(_ el: AXUIElement, _ attr: String) -> URL? {
        if let u = value(el, attr) as? URL { return u }
        if let s = value(el, attr) as? String { return URL(string: s) }
        return nil
    }
    @discardableResult
    static func set(_ el: AXUIElement, _ attr: String, _ value: Bool) -> Bool {
        AXUIElementSetAttributeValue(el, attr as CFString, value as CFBoolean) == .success
    }
}

/// Electron and Chromium only build their accessibility tree when asked. We ask once per process,
/// on app activation, so text and URLs are readable by the time the user presses the hotkey.
enum AccessibilityOptIn {
    private static var done = Set<pid_t>()
    private static let chromium: Set<String> = [
        "com.google.Chrome", "com.google.Chrome.canary", "company.thebrowser.Browser", "com.brave.Browser",
        "com.microsoft.edgemac", "com.vivaldi.Vivaldi", "com.operasoftware.Opera",
    ]

    static func apply(to app: NSRunningApplication) {
        let pid = app.processIdentifier
        guard !done.contains(pid), let bundle = app.bundleIdentifier else { return }
        let el = AXUIElementCreateApplication(pid)
        AXUIElementSetMessagingTimeout(el, 0.1)
        if isElectron(app) {
            AX.set(el, "AXManualAccessibility", true)
        } else if chromium.contains(bundle) {
            AX.set(el, "AXEnhancedUserInterface", true)
        } else { return }
        done.insert(pid)
    }

    private static func isElectron(_ app: NSRunningApplication) -> Bool {
        guard let url = app.bundleURL else { return false }
        return FileManager.default.fileExists(atPath: url.appendingPathComponent("Contents/Frameworks/Electron Framework.framework").path)
    }
}
