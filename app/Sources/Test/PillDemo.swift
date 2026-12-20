import AppKit

/// `--pill-demo`: plays every pill state with fake data (no mic, no permissions), for visual checks. Exits after ~8 s.
@MainActor
final class PillDemo: NSObject, NSApplicationDelegate {
    private let model = PillModel()
    private lazy var panel = PillPanel(model: model)

    func applicationDidFinishLaunching(_ note: Notification) {
        model.onVisibilityChange = { [weak self] v in v ? self?.panel.present() : self?.panel.orderOut(nil) }
        let words = "uh so the jump in my game feels kinda floaty make it feel good like celeste".split(separator: " ")
        let prompt = "Make the player's jump feel tighter, like Celeste. Unity 2D. Add coyote time, jump buffering and variable jump height."
        model.startRecording()
        print("panel frame: \(NSStringFromRect(panel.frame))")
        for i in 0..<60 {
            after(Double(i) * 0.05) { self.model.push(level: Float(0.35 + 0.6 * abs(sin(Double(i) * 0.7)))) }
        }
        for (i, _) in words.enumerated() {
            after(Double(i) * 0.2) { self.model.partial = words.prefix(i + 1).joined(separator: " ") }
        }
        after(3.0) { self.model.startProcessing(raw: false) }
        for (i, chunk) in prompt.split(separator: " ").enumerated() {
            after(4.2 + Double(i) * 0.04) { self.model.appendPreview(String(chunk) + " ") }
        }
        after(5.4) { self.model.showDone(terms: ["coyote time", "jump buffer", "variable jump height"], note: nil) }
        after(8.0) { exit(0) }
    }

    private func after(_ s: Double, _ f: @escaping @MainActor @Sendable () -> Void) {
        DispatchQueue.main.asyncAfter(deadline: .now() + s, execute: f)
    }
}
