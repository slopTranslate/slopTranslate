import SwiftUI

/// Everything the floating pill shows. Mutated on the main thread only.
@MainActor
final class PillModel: ObservableObject {
    enum Phase: Equatable { case hidden, recording, processing, streaming, done, message }

    @Published var phase: Phase = .hidden
    @Published var levels: [CGFloat] = Array(repeating: 0, count: PillModel.bars)
    @Published var partial = ""
    @Published var preview = ""
    @Published var terms: [String] = []
    @Published var note: String?
    @Published var rawMode = false

    static let bars = 24
    private var hideWork: DispatchWorkItem?
    var onVisibilityChange: ((Bool) -> Void)?

    func startRecording() {
        cancelHide()
        partial = ""; preview = ""; terms = []; note = nil
        levels = Array(repeating: 0, count: Self.bars)
        set(.recording)
    }

    func push(level: Float) {
        guard phase == .recording else { return }
        levels.removeFirst()
        levels.append(CGFloat(level))
    }

    func startProcessing(raw: Bool) { rawMode = raw; set(.processing) }

    func appendPreview(_ delta: String) {
        guard phase == .processing || phase == .streaming else { return }
        preview += delta
        if phase != .streaming { set(.streaming) }
    }

    func showDone(terms: [String], note: String?) {
        self.terms = terms
        self.note = note
        set(.done)
        hide(after: terms.isEmpty && note == nil ? 0.9 : 2.4)
    }

    func flash(_ message: String) {
        note = message
        terms = []
        set(.message)
        hide(after: 1.8)
    }

    func hide() { cancelHide(); set(.hidden) }

    private func hide(after seconds: Double) {
        cancelHide()
        let work = DispatchWorkItem { [weak self] in self?.set(.hidden) }
        hideWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds, execute: work)
    }

    private func cancelHide() { hideWork?.cancel(); hideWork = nil }

    private func set(_ p: Phase) {
        let wasVisible = phase != .hidden
        withAnimation(.spring(response: 0.28, dampingFraction: 0.86)) { phase = p }
        if wasVisible != (p != .hidden) { onVisibilityChange?(p != .hidden) }
    }
}
