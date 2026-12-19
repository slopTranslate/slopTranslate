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

    init(pill: PillModel) { self.pill = pill }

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
        t.begin(inputFormat: recorder.inputFormat, hints: Pipeline.speechHints)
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
        startApp = NSWorkspace.shared.frontmostApplication
        let app = startApp
        contextTask = Task { await ContextCapture.capture(app) }
        if let key = KeyStore.load() {
            LLMClient(config: .init(baseURL: settings.baseURL, model: settings.model, apiKey: key)).prewarm()
        }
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
            let pill = self.pill
            let out = await self.pipeline.run(
                said: said, mode: self.settings.mode, context: context, raw: raw, apiKey: KeyStore.load(),
                baseURL: self.settings.baseURL, model: self.settings.model,
                onDelta: { d in DispatchQueue.main.async { pill.appendPreview(d) } })
            guard !Task.isCancelled else { return }
            self.deliver(out, context: context, latencyMs: released.ms, speechMs: speechMs)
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
        Log.info("done in \(latencyMs) ms (speech \(speechMs), engine \(out.engineMs), first token \(out.firstTokenMs), llm \(out.llmMs))")
        switch Inserter.insert(out.text) {
        case .pasted:
            if raw { pill.showDone(terms: [], note: nil) }
            else { pill.showDone(terms: out.terms, note: out.note) }
        case .copiedOnly:
            pill.flash("Copied. Allow Accessibility to auto-paste", kind: .warning)
        case .secureField:
            pill.flash("Password field, not pasted", kind: .warning)
        case .failed(let why):
            pill.flash(why, kind: .warning)
        }
        HistoryStore.shared.add(HistoryEntry(
            said: out.said, output: out.text, mode: raw ? "raw" : settings.mode.rawValue, app: context.appName,
            domains: out.request?.domains ?? [], terms: out.terms, fellBack: out.fellBack, latencyMs: latencyMs))
        transcriber = nil
        phase = .idle
    }

    private func finish(note: String, kind: PillModel.MessageKind = .info) {
        transcriber = nil
        phase = .idle
        pill.flash(note, kind: kind)
    }
}
