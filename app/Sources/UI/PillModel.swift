import SwiftUI

/// Everything the floating pill shows. Mutated on the main thread only.
///
/// Phases: recording (waveform + live words) -> processing (card at its final height holds the transcript, the
/// waveform settles into a shimmering hairline) -> streaming (prompt lines type in at the top and push your words
/// down and out) -> done (one calm line) -> hidden. `message` is a one-line state (cancelled, nothing heard, ...);
/// `hint` is the one-time "Hold fn in any app" capsule shown after onboarding.
@MainActor
final class PillModel: ObservableObject {
    enum Phase: Equatable { case hidden, recording, processing, streaming, done, message, hint }
    enum MessageKind: Equatable { case info, cancelled, nothingHeard, warning, copied }

    /// A prompt word on its own clock: it starts typing in at `at`.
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
            if phase == .recording { liveWords = Self.words(partial); StreamerOverlay.shared.live(partial) }
            // A final partial can land just after release: refresh the held transcript until the morph starts.
            else if phase == .processing, prompt.isEmpty { transcript = Self.words(partial); rescore() }
        }
    }
    @Published private(set) var liveWords: [String] = []
    @Published private(set) var transcript: [String] = []
    /// Only the words that fit the 4-line window; the rest is never animated (it is already pasted).
    @Published private(set) var prompt: [TimedWord] = []
    /// The prompt is longer than the window: the last line freezes under a bottom fade.
    @Published private(set) var promptOverflows = false
    /// When the words you said (whatever is still in the window) fade out after the last prompt word.
    @Published private(set) var transcriptFadeAt: Date?
    @Published var terms: [String] = []
    @Published var note: String?
    /// Route as_said: nothing to translate, the words went in as said (no model call).
    @Published var asSaid = false
    @Published var messageKind: MessageKind = .info
    @Published var rawMode = false
    @Published var mode: Mode = .sharpen
    /// The first successful rewrite ever: done reads "First unslop · N new terms" once.
    @Published private(set) var firstUnslop = false
    /// When the morph has finished playing; the done capsule waits for it.
    @Published private(set) var morphEnd: Date = .distantPast
    /// The slop in what you said (`slop_score`), and per transcript word the span kind that drips (nil = stays).
    @Published private(set) var slop: SlopScore = .zero
    @Published private(set) var dripKinds: [String?] = []
    /// The slop drip on release; nil when there is nothing to drip (or Raw).
    @Published private(set) var drip: Drip?
    /// A rare done line instead of "Pasted" (see `Egg`).
    @Published private(set) var egg: Egg?

    static let bars = 28
    static let half = bars / 2
    /// Strict typing rhythm: one word every 28 ms, a short beat before each new line, a lead-in before the first.
    static let stagger: TimeInterval = 0.028
    static let linePause: TimeInterval = 0.12
    static let leadIn: TimeInterval = 0.14
    /// 3 x stagger: never more than three words in transition at once.
    static let wordDuration: TimeInterval = 0.084
    static let transcriptFade: TimeInterval = 0.2
    static let windowLines = 3
    static let textWidth: CGFloat = 376        // 440 card - 2 x 32 inset

    /// Prompt typeface: SF Pro Text Medium 13 (default) or SF Mono 12. Previews render both.
    static var promptMono = false
    static var promptSize: CGFloat { promptMono ? 12 : 13 }
    static func promptLayout(_ words: [String]) -> WordLayout.Result {
        WordLayout.layout(words, mono: promptMono, size: promptSize, width: textWidth, medium: !promptMono)
    }

    /// Set by `--design-preview`: the one-time flags are neither read nor written.
    static var previewMode = false
    // One-time onboarding flags, persisted.
    private static let d = UserDefaults.standard
    static var hintPending: Bool {
        get { d.bool(forKey: "ui.hintPending") } set { d.set(newValue, forKey: "ui.hintPending") }
    }
    static var firstUnslopShown: Bool {
        get { d.bool(forKey: "ui.firstUnslopShown") } set { d.set(newValue, forKey: "ui.firstUnslopShown") }
    }

    private var smoothed: CGFloat = 0
    private var previewText = ""
    private var hideWork: DispatchWorkItem?
    private var doneWork: DispatchWorkItem?
    var onVisibilityChange: ((Bool) -> Void)?

    var preview: String { previewText }

    func startRecording() {
        cancelPending()
        if !Self.previewMode, Self.hintPending { Self.hintPending = false }  // the hint has done its job: never again
        partial = ""; liveWords = []; previewText = ""; transcript = []; prompt = []
        promptOverflows = false; transcriptFadeAt = nil; firstUnslop = false
        slop = .zero; dripKinds = []; drip = nil; egg = nil
        terms = []; note = nil; rawMode = false; asSaid = false; smoothed = 0
        levels = Array(repeating: 0, count: Self.half)
        morphEnd = .distantPast
        set(.recording)
    }

    /// The one-time handoff hint after onboarding. Stays until the first real dictation.
    func showHint() {
        cancelPending()
        note = nil; terms = []
        set(.hint)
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
        mode = Settings.shared.mode
        transcript = Self.words(partial)
        rescore()
        let n = dripKinds.compactMap { $0 }.count
        drip = raw || n == 0 ? nil : Drip(start: Date(), count: n)
        StreamerOverlay.shared.said(partial, prompt: "")
        set(.processing)
    }

    /// Scores the held transcript. The drip keeps its start; only its word count follows a late final partial.
    private func rescore() {
        slop = Slop.score(transcript.joined(separator: " "))
        dripKinds = Slop.dripKinds(transcript, slop)
        if let d = drip { drip = Drip(start: d.start, count: dripKinds.compactMap { $0 }.count) }
    }

    func appendPreview(_ delta: String) {
        guard phase == .processing || phase == .streaming else { return }
        previewText += delta
        schedule(final: false)
        StreamerOverlay.shared.prompt(previewText)
        if phase != .streaming, !prompt.isEmpty { set(.streaming) }
    }

    func showDone(terms: [String], note: String?, final: String? = nil, asSaid: Bool = false) {
        cancelPending()
        self.asSaid = asSaid
        // A guard retry or a mid-stream failover can paste different text than what streamed in.
        // Keep the words both agree on, retype the rest, so the pill always shows what was pasted.
        if let final, final.trimmingCharacters(in: .whitespacesAndNewlines) != previewText.trimmingCharacters(in: .whitespacesAndNewlines) {
            let new = Self.tokens(final)
            var keep = 0
            while keep < prompt.count, keep < new.count, prompt[keep].text == new[keep] { keep += 1 }
            prompt = Array(prompt.prefix(keep))
            previewText = final
            StreamerOverlay.shared.prompt(final)
        }
        schedule(final: true)
        self.terms = terms
        self.note = note
        if !Self.previewMode, !rawMode, !asSaid, note == nil, !Self.firstUnslopShown {
            firstUnslop = true
            Self.firstUnslopShown = true
        }
        if !Self.previewMode {
            let said = transcript.joined(separator: " ")
            egg = Personality.didPaste(said: said, score: slop, eligible: !rawMode && !asSaid && note == nil && !firstUnslop)
            StreamerOverlay.shared.said(said, prompt: previewText)
        }
        // Let the visible lines finish typing (never raced), hold a beat on them, then collapse.
        let wait = prompt.isEmpty ? 0 : max(0, morphEnd.timeIntervalSinceNow) + (promptOverflows ? 0.6 : 0.4)
        let work = DispatchWorkItem { [weak self] in
            guard let self else { return }
            self.set(.done)
            self.hide(after: self.firstUnslop ? 2.6 : self.egg.map(\.hold) ?? (note == nil ? (terms.isEmpty ? 1.1 : 1.6) : 2.2))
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
        hide(after: kind == .copied ? 2.6 : 1.8)
    }

    func hide() { cancelPending(); set(.hidden) }

    // MARK: - Morph scheduling

    /// Word k's appear time for tokens[from...], continuing after `after`: 28 ms per word, +0.12 s before a new
    /// line (so the line opens before its first word lands), a 0.14 s lead-in before the very first word.
    static func timeline(_ tokens: [String], from k0: Int, after: Date) -> [Date] {
        let lay = promptLayout(tokens)
        var t = after, out: [Date] = []
        var prevLine: Int? = tokens.indices.prefix(k0).last(where: { tokens[$0] != "\n" }).map { lay.items[$0].line }
        for i in k0..<tokens.count {
            if tokens[i] == "\n" { out.append(t); continue }
            let line = lay.items[i].line
            t = t.addingTimeInterval(prevLine == nil ? leadIn : (line != prevLine ? stagger + linePause : stagger))
            prevLine = line
            out.append(t)
        }
        return out
    }

    /// The tokens that fit the window, and whether the prompt runs past it.
    static func windowed(_ tokens: [String]) -> (count: Int, overflows: Bool) {
        let lay = promptLayout(tokens)
        if let cut = lay.items.first(where: { $0.line >= windowLines }) { return (cut.index, true) }
        return (tokens.count, false)
    }

    /// Turns the streamed text into timed words for the visible window only. Words past the window are never
    /// animated: the window freezes under a bottom fade and the done capsule follows.
    private func schedule(final: Bool) {
        var tokens = Self.tokens(previewText)
        if !final, let last = previewText.last, !last.isWhitespace, !tokens.isEmpty { tokens.removeLast() }
        let (count, overflows) = Self.windowed(tokens)
        if overflows { promptOverflows = true }
        let target = Array(tokens.prefix(count))
        if target.count > prompt.count {
            let now = Date()
            // The first line opens only once the drip has closed its gaps (0.12 s line beat - 0.14 s lead-in).
            let floor = prompt.isEmpty ? (drip.map { $0.end.addingTimeInterval(-0.02) } ?? now) : now
            let times = Self.timeline(target, from: prompt.count, after: max(now, floor, prompt.last?.at ?? now))
            var added = prompt
            for (k, at) in times.enumerated() {
                let i = prompt.count + k
                added.append(TimedWord(id: i, text: target[i], at: at))
            }
            prompt = added
            morphEnd = (prompt.last?.at ?? now).addingTimeInterval(Self.wordDuration)
        }
        if final || overflows, !prompt.isEmpty, transcriptFadeAt == nil {
            let fade = max(Date(), morphEnd)
            transcriptFadeAt = fade
            morphEnd = fade.addingTimeInterval(Self.transcriptFade)
        }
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

    /// Builds a frozen state for `--design-preview` and the onboarding loop (no timers, explicit clocks).
    /// For the morph, the prompt starts typing at `morphStart` with the real rhythm.
    func stage(_ phase: Phase, partial: String = "", levels: [CGFloat]? = nil, prompt promptText: String = "",
               morphStart: Date? = nil, terms: [String] = [], note: String? = nil,
               kind: MessageKind = .info, raw: Bool = false, mode: Mode = .sharpen, firstUnslop: Bool = false,
               dripAt: Date? = nil, egg: Egg? = nil, asSaid: Bool = false) {
        self.asSaid = asSaid
        self.partial = partial
        liveWords = Self.words(partial)
        if let levels { self.levels = levels }
        rawMode = raw; self.mode = mode; self.terms = terms; self.note = note; messageKind = kind
        self.firstUnslop = firstUnslop
        self.egg = egg
        transcript = Self.words(partial)
        drip = nil
        rescore()
        let n = dripKinds.compactMap { $0 }.count
        if let dripAt, !raw, n > 0 { drip = Drip(start: dripAt, count: n) }
        prompt = []; promptOverflows = false; transcriptFadeAt = nil
        if let morphStart, !promptText.isEmpty {
            let all = Self.tokens(promptText)
            let (count, overflows) = Self.windowed(all)
            let target = Array(all.prefix(count))
            let times = Self.timeline(target, from: 0, after: max(morphStart, drip.map { $0.end.addingTimeInterval(-0.02) } ?? morphStart))
            prompt = target.enumerated().map { TimedWord(id: $0.offset, text: $0.element, at: times[$0.offset]) }
            promptOverflows = overflows
            let end = (times.last ?? morphStart).addingTimeInterval(Self.wordDuration)
            transcriptFadeAt = end
            morphEnd = end.addingTimeInterval(Self.transcriptFade)
        }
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
