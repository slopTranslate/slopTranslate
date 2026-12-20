import AppKit
import SwiftUI

enum AppWindow { case settings, history, onboarding, slopReport }

/// Creates each SwiftUI window once and brings it forward on demand (the app has no Dock icon).
@MainActor
final class WindowManager {
    private var windows: [AppWindow: NSWindow] = [:]
    /// The app's one window manager, so views (History's "Slop Report") can open windows too.
    static weak var main: WindowManager?
    init() { Self.main = self }

    func show(_ kind: AppWindow) {
        let window = windows[kind] ?? make(kind)
        windows[kind] = window
        NSApp.activate()
        window.makeKeyAndOrderFront(nil)
    }

    func close(_ kind: AppWindow) { windows[kind]?.close() }

    /// Onboarding finished: the window shrinks toward the menu bar icon and fades, then closes.
    var onHandoff: (() -> Void)?
    func shrinkAway(_ kind: AppWindow, toward target: NSRect?, completion: @escaping () -> Void) {
        guard let w = windows[kind], w.isVisible else { completion(); return }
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
                self.windows[kind] = nil  // rebuilt fresh (full size) next time Setup is opened
                completion()
            }
        })
    }

    private func make(_ kind: AppWindow) -> NSWindow {
        let (title, view, size, resizable): (String, AnyView, NSSize, Bool) = switch kind {
        case .settings: ("Settings", AnyView(SettingsView()), NSSize(width: 520, height: 640), false)
        case .history: ("History", AnyView(HistoryView()), NSSize(width: 620, height: 640), true)
        case .onboarding: ("Set up slopTranslate",
                           AnyView(OnboardingView(onDone: { [weak self] in self?.close(.onboarding) },
                                                  onHandoff: { [weak self] in self?.onHandoff?() })),
                           NSSize(width: 640, height: OnboardingView.height), false)
        case .slopReport: ("Slop Report", AnyView(SlopReportView()), SlopReportView.windowSize, false)
        }
        let w = Self.inkWindow(title: title, view: view, size: size, resizable: resizable)
        if kind == .onboarding { w.appearance = NSAppearance(named: .darkAqua) }  // always the black stage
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
}
