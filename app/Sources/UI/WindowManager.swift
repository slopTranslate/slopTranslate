import AppKit
import SwiftUI

/// What a menu item, a shortcut or a view can open: the main window (at a tab, or nil for the last tab),
/// or the first-run onboarding, which stays its own black window.
enum AppWindow: Hashable {
    case main(HubTab?)
    case onboarding

    static var home: AppWindow { .main(.home) }
    static var history: AppWindow { .main(.history) }
    static var slopReport: AppWindow { .main(.slopReport) }
    static var settings: AppWindow { .main(.settings) }
    static var setup: AppWindow { .main(.setup) }

    /// The tab this opens in the main window (nil for onboarding, or for "the last tab").
    var hubTab: HubTab? { if case .main(let t) = self { t } else { nil } }
}

/// Creates each window once and brings it forward on demand. While the main window is open the app is a regular
/// app (Dock icon, Cmd-Tab); when it closes the app goes back to living in the menu bar only.
@MainActor
final class WindowManager: NSObject, NSWindowDelegate {
    private var onboarding: NSWindow?
    private var hub: NSWindow?
    let router: HubRouter
    /// The app's one window manager, so views (History's "Slop Report") can open windows too.
    static weak var main: WindowManager?

    init(router: HubRouter? = nil) {
        self.router = router ?? .shared
        super.init()
        Self.main = self
    }

    func show(_ kind: AppWindow) {
        switch kind {
        case .main(let tab): showHub(at: tab)
        case .onboarding:
            let w = onboarding ?? makeOnboarding()
            onboarding = w
            NSApp.activate()
            w.makeKeyAndOrderFront(nil)
        }
    }

    func close(_ kind: AppWindow) {
        switch kind {
        case .main: hub?.close()
        case .onboarding: onboarding?.close()
        }
    }

    var isHubOpen: Bool { hub?.isVisible ?? false }

    private func showHub(at tab: HubTab?) {
        router.open(tab)
        let w = hub ?? makeHub()
        hub = w
        if NSApp.activationPolicy() != .regular {
            NSApp.setActivationPolicy(.regular)
            if let icon = AppIcon.image { NSApp.applicationIconImage = icon }
        }
        NSApp.activate()
        w.makeKeyAndOrderFront(nil)
    }

    func windowWillClose(_ note: Notification) {
        guard let w = note.object as? NSWindow, w === hub else { return }
        NSApp.setActivationPolicy(.accessory)
    }

    /// Onboarding finished: the window shrinks toward the menu bar icon and fades, then closes.
    var onHandoff: (() -> Void)?
    func shrinkAway(_ kind: AppWindow, toward target: NSRect?, completion: @escaping () -> Void) {
        guard kind == .onboarding, let w = onboarding, w.isVisible else { completion(); return }
        let end: NSRect = target.map { NSRect(x: $0.midX - 20, y: $0.midY - 14, width: 40, height: 28) }
            ?? w.frame.insetBy(dx: w.frame.width * 0.4, dy: w.frame.height * 0.4)
        NSAnimationContext.runAnimationGroup({ ctx in
            ctx.duration = 0.5
            ctx.timingFunction = CAMediaTimingFunction(controlPoints: 0.4, 0, 0.2, 1)
            w.animator().setFrame(end, display: true)
            w.animator().alphaValue = 0
        }, completionHandler: {
            MainActor.assumeIsolated {
                w.close()
                w.alphaValue = 1
                self.onboarding = nil  // rebuilt fresh (full size) next time Setup is run
                completion()
            }
        })
    }

    private func makeOnboarding() -> NSWindow {
        let view = OnboardingView(onDone: { [weak self] in self?.close(.onboarding) },
                                  onHandoff: { [weak self] in self?.onHandoff?() })
        let w = Self.inkWindow(title: "Set up slopTranslate", view: AnyView(view),
                               size: NSSize(width: 640, height: OnboardingView.height), resizable: false)
        w.appearance = NSAppearance(named: .darkAqua)  // always the black stage
        return w
    }

    private func makeHub() -> NSWindow {
        let view = HubLiveView(router: router, onRunSetup: { [weak self] in self?.show(.onboarding) })
        let w = Self.inkWindow(title: "slopTranslate", view: AnyView(view), size: HubView.size, resizable: true)
        (w.contentViewController as? NSHostingController<AnyView>)?.sizingOptions = []  // the window owns the size
        w.setContentSize(HubView.size)
        w.contentMinSize = HubView.minSize
        w.isMovableByWindowBackground = false  // the sidebar and panes are full of controls
        w.tabbingMode = .disallowed
        w.delegate = self
        w.setFrameAutosaveName("slopTranslate.main")  // size and place survive relaunches
        return w
    }

    /// Ink chrome: content runs under a transparent title bar, no title text, the surface color as the background.
    static func inkWindow(title: String, view: AnyView, size: NSSize, resizable: Bool) -> NSWindow {
        var style: NSWindow.StyleMask = [.titled, .closable, .miniaturizable, .fullSizeContentView]
        if resizable { style.insert(.resizable) }
        let w = NSWindow(contentRect: NSRect(origin: .zero, size: size), styleMask: style, backing: .buffered, defer: false)
        w.title = title
        w.titleVisibility = .hidden
        w.titlebarAppearsTransparent = true
        w.isMovableByWindowBackground = true
        w.backgroundColor = NSColor(name: nil) { $0.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
            ? NSColor(white: 0.039, alpha: 1) : NSColor(white: 0.98, alpha: 1) }
        w.standardWindowButton(.zoomButton)?.isHidden = !resizable
        w.contentViewController = NSHostingController(rootView: view)
        w.setContentSize(size)
        if resizable { w.contentMinSize = NSSize(width: 520, height: 420) }
        w.isReleasedWhenClosed = false
        w.center()
        return w
    }

    // MARK: - Main menu

    /// Shown while the app is a regular app. Gives text fields Cut/Copy/Paste/Undo, and Cmd+1...5 / Cmd+, / Cmd+W.
    func installMainMenu() {
        let bar = NSMenu()
        func sub(_ title: String, _ items: [NSMenuItem]) -> NSMenu {
            let top = NSMenuItem(title: title, action: nil, keyEquivalent: "")
            let m = NSMenu(title: title)
            items.forEach(m.addItem)
            top.submenu = m
            bar.addItem(top)
            return m
        }
        func item(_ title: String, _ sel: Selector?, _ key: String, _ mods: NSEvent.ModifierFlags = .command,
                  target: AnyObject? = nil, tag: Int = 0) -> NSMenuItem {
            let mi = NSMenuItem(title: title, action: sel, keyEquivalent: key)
            mi.keyEquivalentModifierMask = mods
            mi.target = target
            mi.tag = tag
            return mi
        }
        _ = sub("slopTranslate", [
            item("About slopTranslate", #selector(NSApplication.orderFrontStandardAboutPanel(_:)), ""),
            .separator(),
            item("Settings…", #selector(openSettingsItem), ",", target: self),
            .separator(),
            item("Hide slopTranslate", #selector(NSApplication.hide(_:)), "h"),
            item("Hide Others", #selector(NSApplication.hideOtherApplications(_:)), "h", [.command, .option]),
            item("Show All", #selector(NSApplication.unhideAllApplications(_:)), ""),
            .separator(),
            item("Quit slopTranslate", #selector(NSApplication.terminate(_:)), "q"),
        ])
        _ = sub("Edit", [
            item("Undo", Selector(("undo:")), "z"),
            item("Redo", Selector(("redo:")), "z", [.command, .shift]),
            .separator(),
            item("Cut", #selector(NSText.cut(_:)), "x"),
            item("Copy", #selector(NSText.copy(_:)), "c"),
            item("Paste", #selector(NSText.paste(_:)), "v"),
            item("Select All", #selector(NSText.selectAll(_:)), "a"),
        ])
        _ = sub("View", HubTab.allCases.map { item($0.title, #selector(openTabItem(_:)), $0.key, target: self, tag: $0.rawValue) })
        let window = sub("Window", [
            item("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m"),
            item("Close", #selector(NSWindow.performClose(_:)), "w"),
        ])
        NSApp.mainMenu = bar
        NSApp.windowsMenu = window
    }

    @objc private func openSettingsItem() { show(.settings) }
    @objc private func openTabItem(_ sender: NSMenuItem) { show(.main(HubTab(rawValue: sender.tag))) }
}
