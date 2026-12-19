import SwiftUI

/// Everything the floating pill shows. Mutated on the main thread only.
///
/// Phases: recording (waveform + live words) -> processing (card holds the transcript, waveform settles flat)
/// -> streaming (transcript words dissolve as prompt words type in) -> done (capsule with "+ term" chips) -> hidden.
/// `message` is a calm one-line state (cancelled, nothing heard, copied only, ...).
@MainActor
final class PillModel: ObservableObject {
    enum Phase: Equatable { case hidden, recording, processing, streaming, done, message }
    enum MessageKind: Equatable { case info, cancelled, nothingHeard, warning }

    /// A word on its own clock: prompt words appear at `at`, transcript words dissolve at `at`.
    struct TimedWord: Identifiable, Equatable {
        let id: Int
        var text: String
        var at: Date?
        var isBreak: Bool { text == "\n" }
    }

    @Published var phase: Phase = .hidden
    /// Smoothed level history, newest first. The view mirrors it from the center outwards.
    @Published var levels: [CGFloat] = Array(repeating: 0, count: PillModel.half)
    @Published var partial = "" {
        didSet {
            if phase == .recording { liveWords = Self.words(partial) }
            // A final partial can land just after release: refresh the held transcript until the morph starts.
            else if phase == .processing, prompt.isEmpty {
                transcript = Self.words(partial).enumerated().map { TimedWord(id: $0.offset, text: $0.element, at: nil) }
            }
        }
    }
    @Published private(set) var liveWords: [String] = []
    @Published private(set) var transcript: [TimedWord] = []
    @Published private(set) var prompt: [TimedWord] = []
    @Published var terms: [String] = []
    @Published var note: String?
    @Published var messageKind: MessageKind = .info
    @Published var rawMode = false
    @Published var modeLabel = "sharpen"
    /// When the morph has finished playing; the done capsule waits for it.
    @Published private(set) var morphEnd: Date = .distantPast

    static let bars = 28
    static let half = bars / 2
    static let stagger: TimeInterval = 0.014
    static let wordDuration: TimeInterval = 0.26

    private var smoothed: CGFloat = 0
    private var previewText = ""
    private var hideWork: DispatchWorkItem?
    private var doneWork: DispatchWorkItem?
    var onVisibilityChange: ((Bool) -> Void)?

    var preview: String { previewText }

    func startRecording() {
        cancelPending()
        partial = ""; liveWords = []; previewText = ""; transcript = []; prompt = []
        terms = []; note = nil; rawMode = false; smoothed = 0
        levels = Array(repeating: 0, count: Self.half)
        morphEnd = .distantPast
        set(.recording)
    }

    /// Raw meter level 0...1 from the mic tap (~47 per second). Attack fast, release slow: no jitter.
    func push(level: Float) {
        guard phase == .recording else { return }
        let x = CGFloat(level)
        smoothed += (x - smoothed) * (x > smoothed ? 0.55 : 0.14)
        var l = levels
        l.removeLast()
        l.insert(smoothed, at: 0)
        levels = l
    }

    func startProcessing(raw: Bool) {
        rawMode = raw
        modeLabel = raw ? "raw" : Settings.shared.mode.rawValue
        let words = Self.words(partial)
        transcript = words.enumerated().map { TimedWord(id: $0.offset, text: $0.element, at: nil) }
        set(.processing)
    }

    func appendPreview(_ delta: String) {
        guard phase == .processing || phase == .streaming else { return }
        previewText += delta
        schedule(final: false)
        if phase != .streaming, !prompt.isEmpty { set(.streaming) }
    }

    func showDone(terms: [String], note: String?) {
        cancelPending()
        schedule(final: true)
        compressPending()
        finishTranscript(final: true)
        self.terms = Array(terms.prefix(4))
        self.note = note
        // Let the morph finish (it is compressed when the model outruns the typing), hold a beat, then collapse.
        let wait = prompt.isEmpty ? 0 : max(0, morphEnd.timeIntervalSinceNow) + 0.35
        let work = DispatchWorkItem { [weak self] in
            guard let self else { return }
            self.set(.done)
            self.hide(after: terms.isEmpty && note == nil ? 1.1 : 1.6 + (note == nil ? 0 : 0.6))
        }
        doneWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + wait, execute: work)
    }

    func flash(_ message: String, kind: MessageKind = .info) {
        cancelPending()
        note = message
        messageKind = kind
        terms = []
        set(.message)
        hide(after: 1.8)
    }

    func hide() { cancelPending(); set(.hidden) }

    // MARK: - Morph scheduling

    /// Turns the streamed text into words with appear times (~14 ms apart). If the model is far ahead of the
    /// typing, the stagger shrinks so the whole morph lands within ~0.6 s of the last token.
    private func schedule(final: Bool) {
        var tokens = Self.tokens(previewText)
        if !final, let last = previewText.last, !last.isWhitespace, !tokens.isEmpty { tokens.removeLast() }
        guard tokens.count > prompt.count else { return finishTranscript(final: final) }
        let now = Date()
        let fresh = tokens[prompt.count...]
        var start = max(now, (prompt.last?.at ?? now))
        var added = prompt
        for t in fresh {
            // ~14 ms apart; once the typing runs 0.45 s behind the model, speed up to 4 ms so it never lags far.
            let step = start.timeIntervalSince(now) < 0.45 ? Self.stagger : 0.004
            start = start.addingTimeInterval(t == "\n" ? 0 : step)
            added.append(TimedWord(id: added.count, text: t, at: start))
        }
        prompt = added
        // Transcript word j dissolves exactly when prompt word j types in: a word-for-word handover.
        let visible = prompt.filter { !$0.isBreak }
        for j in transcript.indices where transcript[j].at == nil && j < visible.count {
            transcript[j].at = visible[j].at
        }
        morphEnd = (prompt.last?.at ?? now).addingTimeInterval(Self.wordDuration)
        finishTranscript(final: final)
    }

    /// The text is already pasted: land whatever is still queued within ~0.7 s, keeping the word order and rhythm.
    private func compressPending() {
        let now = Date(), room = 0.7
        let pending = prompt.indices.filter { (prompt[$0].at ?? now) > now }
        guard let first = pending.first, let last = pending.last,
              let firstAt = prompt[first].at, let lastAt = prompt[last].at,
              lastAt.timeIntervalSince(now) > room else { return }
        let span = lastAt.timeIntervalSince(firstAt)
        let target = max(0.05, room - firstAt.timeIntervalSince(now))
        for i in pending {
            let f = span > 0 ? (prompt[i].at ?? now).timeIntervalSince(firstAt) / span : 0
            prompt[i].at = firstAt.addingTimeInterval(f * target)
        }
        let visible = prompt.filter { !$0.isBreak }
        for j in transcript.indices where j < visible.count { transcript[j].at = visible[j].at }
        morphEnd = (prompt.last?.at ?? now).addingTimeInterval(Self.wordDuration)
    }

    private func finishTranscript(final: Bool) {
        guard final else { return }
        var t = max(Date(), prompt.last?.at ?? Date())
        for j in transcript.indices where transcript[j].at == nil {
            t = t.addingTimeInterval(Self.stagger)
            transcript[j].at = t
        }
        if !prompt.isEmpty { morphEnd = max(morphEnd, t.addingTimeInterval(Self.wordDuration)) }
    }

    static func words(_ s: String) -> [String] { s.split(whereSeparator: \.isWhitespace).map(String.init) }

    /// Words plus "\n" markers for paragraph breaks (blank lines collapse to one break).
    static func tokens(_ s: String) -> [String] {
        var out: [String] = []
        for (i, line) in s.components(separatedBy: "\n").enumerated() {
            let w = words(line)
            if i > 0, !w.isEmpty, let last = out.last, last != "\n" { out.append("\n") }
            out += w
        }
        return out
    }

    // MARK: - Preview support

    /// Builds a frozen state for `--design-preview` (no timers, explicit clocks).
    func stage(_ phase: Phase, partial: String = "", levels: [CGFloat]? = nil, prompt promptText: String = "",
               shownPromptWords: Int = 0, at now: Date, terms: [String] = [], note: String? = nil,
               kind: MessageKind = .info, raw: Bool = false, mode: String = "sharpen") {
        self.partial = partial
        liveWords = Self.words(partial)
        if let levels { self.levels = levels }
        rawMode = raw; modeLabel = mode; self.terms = terms; self.note = note; messageKind = kind
        transcript = Self.words(partial).enumerated().map { TimedWord(id: $0.offset, text: $0.element, at: nil) }
        let toks = Self.tokens(promptText)
        // Word k appears at now - (shown - k) * stagger: the last few are mid-animation in the frozen frame.
        prompt = toks.enumerated().map { k, t in
            TimedWord(id: k, text: t, at: now.addingTimeInterval(Double(k - shownPromptWords) * Self.stagger * 2.2))
        }
        let visible = prompt.filter { !$0.isBreak }
        for j in transcript.indices where j < visible.count { transcript[j].at = visible[j].at }
        self.phase = phase
    }

    // MARK: - Private

    private func hide(after seconds: Double) {
        hideWork?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.set(.hidden) }
        hideWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds, execute: work)
    }

    private func cancelPending() {
        hideWork?.cancel(); hideWork = nil
        doneWork?.cancel(); doneWork = nil
    }

    private func set(_ p: Phase) {
        let wasVisible = phase != .hidden
        withAnimation(Ink.spring) { phase = p }
        if wasVisible != (p != .hidden) { onVisibilityChange?(p != .hidden) }
    }
}
