import AppKit
import ApplicationServices

/// Snapshot of the frontmost app taken at key DOWN, off the main thread, in parallel with recording.
/// Every AX call is capped by a messaging timeout so a hung app can't stall dictation.
enum ContextCapture {
    static let browsers: Set<String> = [
        "com.apple.Safari", "com.google.Chrome", "company.thebrowser.Browser", "com.brave.Browser",
        "com.microsoft.edgemac", "com.vivaldi.Vivaldi", "com.operasoftware.Opera", "org.mozilla.firefox",
    ]

    static func capture(_ app: NSRunningApplication?) async -> AppContext {
        guard let app else { return AppContext() }
        let name = app.localizedName, bundle = app.bundleIdentifier, pid = app.processIdentifier
        return await Task.detached(priority: .userInitiated) {
            let clock = Stopwatch()
            let el = AXUIElementCreateApplication(pid)
            AXUIElementSetMessagingTimeout(el, 0.15)
            let window = AX.element(el, kAXFocusedWindowAttribute)
            let title = window.flatMap { AX.string($0, kAXTitleAttribute) }
            let document = window.flatMap { AX.url($0, kAXDocumentAttribute) }
            var ctx = AppContext(appName: name, bundleID: bundle, windowTitle: title)
            if let focused = FocusInspector.focusedElement(),
               AX.string(focused, kAXSubroleAttribute) != (kAXSecureTextFieldSubrole as String),
               let sel = AX.string(focused, kAXSelectedTextAttribute), !sel.isEmpty {
                ctx.selectedText = String(sel.prefix(4000))
            }
            if let bundle, browsers.contains(bundle), let window {
                ctx.url = BrowserURL.find(in: window, budgetMs: 150)
            }
            if let root = ProjectDetector.root(bundleID: bundle, pid: pid, windowTitle: title, document: document) {
                ctx.project = AppContext.Project(root: root, stackHints: ProjectDetector.stackHints(root: root))
            }
            Log.info("context in \(clock.ms) ms: \(name ?? "?") project=\(ctx.project?.root ?? "-")")
            return ctx
        }.value
    }
}

/// Finds the page URL by walking the window's AX tree to the first web area (Safari, Chromium with AX enabled).
enum BrowserURL {
    static func find(in window: AXUIElement, budgetMs: Int) -> String? {
        let clock = Stopwatch()
        var queue = [window], visited = 0
        while !queue.isEmpty, clock.ms < budgetMs, visited < 400 {
            let el = queue.removeFirst()
            visited += 1
            if AX.string(el, kAXRoleAttribute) == "AXWebArea", let url = AX.url(el, kAXURLAttribute),
               let scheme = url.scheme, scheme.hasPrefix("http") {
                return url.absoluteString
            }
            queue.append(contentsOf: AX.children(el))
        }
        return nil
    }
}
