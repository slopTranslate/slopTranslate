import AppKit

/// The push-to-talk state machine: idle -> recording -> processing -> idle.
/// Owns no UI code; it drives `PillModel` and calls the pipeline pieces.
@MainActor
final class DictationController {
    enum Phase { case idle, recording, processing }

    private(set) var phase: Phase = .idle
    var onNeedsSetup: (() -> Void)?

    private let pill: PillModel
    private let recorder = AudioRecorder()
    private let pipeline = Pipeline(engine: Engines.make())
    private let settings = Settings.shared
    private var transcriber: Transcriber?
    private var contextTask: Task<AppContext, Never>?
    private var startApp: NSRunningApplication?
    private var work: Task<Void, Never>?
    private var raw = false
    private let undo = UndoPaste()
    /// Learns "taxes" -> "texts" from the user's own fixes to what we pasted (Settings > Dictionary).
    private let learner: FixLearner
    /// Stack hints and URL seen per app last time (speech hints at key down without waiting for context capture).
    private var lastStack: [String: [String]] = [:]
    private var lastURL: [String: String] = [:]
    /// Who answered the last request: "Cerebras · gpt-oss-120b", "Groq · openai/gpt-oss-120b (failover)". For the pill.
    private(set) var servedBy: String?

    init(pill: PillModel) {
        self.pill = pill
        learner = FixLearner(engine: Engines.make())  // stateless, same engine kind as the pipeline
        // A small moment: "Learned: texts", only when nothing else is on screen.
        learner.onLearned = { [weak self] fixes in
            guard let self, self.phase == .idle, pill.phase == .hidden, let word = fixes.last?.meant else { return }
            pill.flash("Learned: \(word)", kind: .info)
        }
    }

    var engineName: String { pipeline.engine.name }

    func prepareAudio() {
        if Permission.microphone.granted { recorder.prepare() }
    }

    func keyDown() {
        if phase == .processing { cancel(silent: true) }  // a new hold beats a slow previous request
        guard phase == .idle else { return }
        guard Permission.microphone.granted else {
            pill.flash("Microphone access needed", kind: .warning)
            onNeedsSetup?()
            return
        }
        let t = SpeechService.shared.makeTranscriber()
        let pill = pill
        t.onPartial = { text in DispatchQueue.main.async { pill.partial = text } }
        recorder.onBuffer = { [weak t] in t?.append($0) }
        recorder.onLevel = { level in DispatchQueue.main.async { pill.push(level: level) } }
        let front = NSWorkspace.shared.frontmostApplication
        let bundle = front?.bundleIdentifier ?? ""
        let hints = VocabHints.make(bundleID: front?.bundleIdentifier, url: lastURL[bundle],
                                    history: HistoryStore.shared.entries, stack: lastStack[bundle] ?? [],
                                    dictionary: DictionaryStore.shared.hintWords)
        t.begin(inputFormat: recorder.inputFormat, hints: hints)
        let micClock = Stopwatch()
        do { try recorder.start(); Log.info("mic started in \(micClock.ms) ms") } catch {
            t.cancel()
            pill.flash(error.localizedDescription)
            return
        }
        transcriber = t
        phase = .recording
        pill.startRecording()

        // Context and the TLS handshake run while the user is still talking.
        startApp = front
        let app = startApp
        contextTask = Task { await ContextCapture.capture(app) }
        if let first = ModelRouter.chain(settings: settings).first { LLMClient(config: .init(endpoint: first)).prewarm() }
        // Did they fix the last paste? Looked at after the mic is running, so it never delays the recording.
        if learner.isWatching { DispatchQueue.main.async { [learner] in learner.hotkeyPressed() } }
    }

    func keyUp(raw: Bool) {
        guard phase == .recording, let t = transcriber else { return }
        recorder.stop()
        phase = .processing
        self.raw = raw
        pill.startProcessing(raw: raw)
        let released = Stopwatch()
        work = Task { [weak self] in
            guard let self else { return }
            let said = await t.finish()
            let speechMs = released.ms
            guard !Task.isCancelled else { return }
            guard !said.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                self.finish(note: "Nothing heard, nothing pasted", kind: .nothingHeard)
                return
            }
            var context = await self.contextTask?.value ?? AppContext()
            // Focus moved during dictation: paste where the user is now, with that app's context.
            if let now = NSWorkspace.shared.frontmostApplication, now.processIdentifier != self.startApp?.processIdentifier {
                context = await ContextCapture.capture(now)
            }
            let words = DictionaryStore.shared.terms
            if !words.isEmpty { context.dictionary = words }
            let doubts = t.lastUnsure
            if !doubts.isEmpty { context.unsure = doubts }
            let pill = self.pill
            let recent = RecentMemory.items(from: HistoryStore.shared.entries, app: context)
            let out = await self.pipeline.run(
                said: said, mode: self.settings.mode, context: context, raw: raw, recent: recent,
                router: ModelRouter(chain: ModelRouter.chain(settings: self.settings)),
                onDelta: { d in DispatchQueue.main.async { pill.appendPreview(d) } })
            guard !Task.isCancelled else { return }
            self.deliver(out, context: context, latencyMs: released.ms, speechMs: speechMs)
        }
    }

    // MARK: - Fn+Z

    var canUndo: Bool { undo.isArmed }
    func userTyped() { undo.userTyped() }

    /// Fn+Z: the Fn press already started a recording; drop it, then put the user's own words back.
    func undoLastPaste() {
        if phase != .idle { cancel(silent: true) }
        Task {
            switch await undo.perform() {
            case .none: break
            case .replacedViaAX, .replacedViaUndo: pill.flash("Back to your words", kind: .info)
            case .copiedRaw: pill.flash("Your words copied. Press ⌘V", kind: .copied)
            case .failed(let why): pill.flash(why, kind: .warning)
            }
        }
    }

    /// Quick tap or Esc: drop everything, paste nothing.
    func cancel(silent: Bool = false) {
        work?.cancel()
        transcriber?.cancel()
        if recorder.isRunning { recorder.stop() }
        transcriber = nil
        contextTask = nil
        phase = .idle
        silent ? pill.hide() : pill.flash("Cancelled, nothing pasted", kind: .cancelled)
    }

    private func deliver(_ out: Pipeline.Output, context: AppContext, latencyMs: Int, speechMs: Int) {
        servedBy = out.servedBy
        let memory = out.request?.followUp == true ? ", follow-up" : ""
        if let r = out.route, r != "translate" { Log.info("route \(r) (\(out.request?.routeReason ?? ""))") }
        Log.info("done in \(latencyMs) ms (speech \(speechMs), engine \(out.engineMs), first token \(out.firstTokenMs), llm \(out.llmMs)\(out.retried ? ", guard retry \(out.retryMs)" : "")) via \(out.servedBy ?? "none")\(memory)")
        if let b = context.bundleID {
            if let p = context.project { lastStack[b] = p.stackHints }
            if let u = context.url { lastURL[b] = u }
        }
        let target = NSWorkspace.shared.frontmostApplication
        switch Inserter.insert(out.text) {
        case .pasted:
            learner.pasted(out.text)
            // As said: what was pasted already is the user's words, so Fn+Z has nothing to go back to.
            let asSaid = !raw && out.route == "as_said"
            if !raw, !out.fellBack, !asSaid { undo.arm(pasted: out.text, raw: TextCleanup.clean(out.said), app: target) }
            if asSaid { undo.disarm() }
            if raw { pill.showDone(terms: [], note: nil) }
            else { pill.showDone(terms: out.terms, note: out.note, final: out.text, asSaid: asSaid) }
        case .copiedOnly:
            pill.flash("Copied. Press ⌘V", kind: .copied)
        case .secureField:
            pill.flash("Password field, not pasted", kind: .warning)
        case .failed(let why):
            pill.flash(why, kind: .warning)
        }
        HistoryStore.shared.add(HistoryEntry(
            said: out.said, output: out.text, mode: raw ? "raw" : settings.mode.rawValue, app: context.appName,
            domains: out.request?.domains ?? [], terms: out.terms, fellBack: out.fellBack, latencyMs: latencyMs,
            bundleID: context.bundleID, kind: out.request?.kind, servedBy: out.servedBy, retried: out.retried ? true : nil,
            route: raw ? nil : out.route))
        transcriber = nil
        phase = .idle
    }

    private func finish(note: String, kind: PillModel.MessageKind = .info) {
        transcriber = nil
        phase = .idle
        pill.flash(note, kind: kind)
    }
}
