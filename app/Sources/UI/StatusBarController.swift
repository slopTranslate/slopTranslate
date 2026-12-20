import AppKit

/// Menu bar icon + menu: open the main window, mode, stats, copy last result, each tab of the main window, Quit.
@MainActor
final class StatusBarController: NSObject, NSMenuDelegate {
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    private let settings = Settings.shared
    var openWindow: ((AppWindow) -> Void)?
    var statusLine: () -> String? = { nil }

    override init() {
        super.init()
        setRecording(false)
        let menu = NSMenu()
        menu.delegate = self
        item.menu = menu
        DispatchQueue.main.async { StreamerOverlay.shared.restore() }  // back on screen if it was on at quit
    }

    /// Where the icon sits on screen, for the onboarding handoff animation.
    var iconFrame: NSRect? {
        guard let b = item.button, let w = b.window else { return nil }
        return w.convertToScreen(b.convert(b.bounds, to: nil))
    }

    func setRecording(_ on: Bool) {
        item.button?.image = MenuBarGlyph.image(recording: on)
    }

    /// Every menu item that opens a window, and where it lands. All of them open the one main window at a tab;
    /// none opens onboarding (that runs on first launch, or from Setup's "Run setup again").
    static let windowItems: [(title: String, target: AppWindow, key: String)] = [
        ("Open slopTranslate", .main(nil), "o"),
        ("History…", .history, "y"),
        ("Slop Report…", .slopReport, ""),
        ("Settings…", .settings, ","),
        ("Setup & Permissions…", .setup, ""),
    ]
    static func target(_ title: String) -> AppWindow? { windowItems.first { $0.title == title }?.target }

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
        menu.addItem(windowItem("Open slopTranslate"))
        menu.addItem(.separator())
        if let line = statusLine() { menu.addItem(disabled(line)) }
        let h = HistoryStore.shared
        menu.addItem(disabled("\(h.entries.count) prompts · \(h.termsLearned) terms learned"))
        menu.addItem(.separator())
        for mode in Mode.allCases {
            let mi = NSMenuItem(title: mode.displayName, action: #selector(pickMode(_:)), keyEquivalent: "")
            mi.target = self
            mi.representedObject = mode.rawValue
            mi.state = settings.mode == mode ? .on : .off
            menu.addItem(mi)
        }
        menu.addItem(.separator())
        let copy = action("Copy Last Result", #selector(copyLast), "c")
        copy.isEnabled = h.entries.first != nil
        menu.addItem(copy)
        menu.addItem(windowItem("History…"))
        menu.addItem(windowItem("Slop Report…"))
        if Personality.streamerUnlocked {
            let s = action("Streamer Mode", #selector(toggleStreamer), "")
            s.state = StreamerOverlay.shared.isOn ? .on : .off
            menu.addItem(s)
        }
        menu.addItem(windowItem("Settings…"))
        menu.addItem(windowItem("Setup & Permissions…"))
        menu.addItem(.separator())
        menu.addItem(NSMenuItem(title: "Quit slopTranslate", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"))
    }

    private func disabled(_ title: String) -> NSMenuItem {
        let mi = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        mi.attributedTitle = NSAttributedString(string: title, attributes: [
            .font: NSFont.systemFont(ofSize: 13),
            .foregroundColor: NSColor.secondaryLabelColor])
        mi.isEnabled = false
        return mi
    }

    private func action(_ title: String, _ sel: Selector, _ key: String) -> NSMenuItem {
        let mi = NSMenuItem(title: title, action: sel, keyEquivalent: key)
        mi.target = self
        return mi
    }

    @objc private func pickMode(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let m = Mode(rawValue: raw) { settings.mode = m }
    }
    @objc private func copyLast() {
        guard let last = HistoryStore.shared.entries.first else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(last.output, forType: .string)
    }
    @objc private func toggleStreamer() { StreamerOverlay.shared.toggle() }
    @objc private func openItem(_ sender: NSMenuItem) {
        if let title = sender.representedObject as? String, let target = Self.target(title) { openWindow?(target) }
    }

    private func windowItem(_ title: String) -> NSMenuItem {
        let mi = action(title, #selector(openItem(_:)), Self.windowItems.first { $0.title == title }?.key ?? "")
        mi.representedObject = title
        return mi
    }
}
