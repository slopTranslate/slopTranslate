import AppKit
import SwiftUI

enum AppWindow { case settings, history, onboarding }

/// Creates each SwiftUI window once and brings it forward on demand (the app has no Dock icon).
@MainActor
final class WindowManager {
    private var windows: [AppWindow: NSWindow] = [:]

    func show(_ kind: AppWindow) {
        let window = windows[kind] ?? make(kind)
        windows[kind] = window
        NSApp.activate()
        window.makeKeyAndOrderFront(nil)
    }

    func close(_ kind: AppWindow) { windows[kind]?.close() }

    private func make(_ kind: AppWindow) -> NSWindow {
        let (title, view, size): (String, AnyView, NSSize) = switch kind {
        case .settings: ("Settings", AnyView(SettingsView()), NSSize(width: 460, height: 420))
        case .history: ("History", AnyView(HistoryView()), NSSize(width: 620, height: 560))
        case .onboarding: ("Set up slopTranslate", AnyView(OnboardingView { [weak self] in self?.close(.onboarding) }), NSSize(width: 520, height: 470))
        }
        let w = NSWindow(contentRect: NSRect(origin: .zero, size: size),
                         styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        w.title = title
        w.contentViewController = NSHostingController(rootView: view)
        w.setContentSize(size)
        w.isReleasedWhenClosed = false
        w.center()
        return w
    }
}
