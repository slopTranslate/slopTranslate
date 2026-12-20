import AppKit
import SwiftUI

/// Borderless, non-activating, click-through panel at the bottom center of the active screen. Never takes focus.
final class PillPanel: NSPanel {
    init(model: PillModel) {
        super.init(contentRect: NSRect(x: 0, y: 0, width: 640, height: 240),
                   styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        isFloatingPanel = true
        level = .statusBar
        backgroundColor = .clear
        isOpaque = false
        hasShadow = false
        ignoresMouseEvents = true
        hidesOnDeactivate = false
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        contentView = NSHostingView(rootView: PillView(model: model))
    }

    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }

    private var dismissal: DispatchWorkItem?

    func present() {
        dismissal?.cancel(); dismissal = nil
        let mouse = NSEvent.mouseLocation
        let screen = NSScreen.screens.first { $0.frame.contains(mouse) } ?? NSScreen.main
        if let vf = screen?.visibleFrame {
            // The card sits 28 pt above the Dock area; the panel has 20 pt of shadow room under it.
            setFrameOrigin(NSPoint(x: vf.midX - frame.width / 2, y: vf.minY + 8))
        }
        orderFrontRegardless()
    }

    /// Orders out after the SwiftUI fade has played, unless the pill comes back first.
    func dismiss() {
        dismissal?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.orderOut(nil) }
        dismissal = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.45, execute: work)
    }
}
