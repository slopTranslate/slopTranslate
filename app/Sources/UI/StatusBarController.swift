import AppKit

/// Menu bar icon + menu: mode, stats, copy last result, History, Settings, Setup, Quit.
@MainActor
final class StatusBarController: NSObject, NSMenuDelegate {
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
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

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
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
        menu.addItem(action("History…", #selector(history), "y"))
        menu.addItem(action("Slop Report…", #selector(slopReport), ""))
        if Personality.streamerUnlocked {
            let s = action("Streamer Mode", #selector(toggleStreamer), "")
            s.state = StreamerOverlay.shared.isOn ? .on : .off
            menu.addItem(s)
        }
        menu.addItem(action("Settings…", #selector(prefs), ","))
        menu.addItem(action("Setup & Permissions…", #selector(setup), ""))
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
    @objc private func history() { openWindow?(.history) }
    @objc private func slopReport() { openWindow?(.slopReport) }
    @objc private func toggleStreamer() { StreamerOverlay.shared.toggle() }
    @objc private func prefs() { openWindow?(.settings) }
    @objc private func setup() { openWindow?(.onboarding) }
}
