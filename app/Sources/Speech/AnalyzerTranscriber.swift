import AVFoundation
import Speech

/// Live on-device transcription with SpeechAnalyzer + SpeechTranscriber (macOS 26).
/// Raw mic buffers are queued in `raw` from the first callback; a pump task converts them to the
/// analyzer's format once the analyzer is ready, so nothing said during setup is lost.
final class AnalyzerTranscriber: Transcriber {
    static let options = SpeechAnalyzer.Options(priority: .userInitiated, modelRetention: .processLifetime)
    let backend = "SpeechAnalyzer"
    var onPartial: ((String) -> Void)?

    private let locale: Locale
    private let raw: AsyncStream<AVAudioPCMBuffer>
    private let rawIn: AsyncStream<AVAudioPCMBuffer>.Continuation
    private var work: Task<(String, [Unsure]), Never>?
    private(set) var lastUnsure: [Unsure] = []

    /// The progressive preset as is, plus alternatives and per-word confidence (for `lastUnsure`).
    static func makeModule(locale: Locale) -> SpeechTranscriber {
        let p = SpeechTranscriber.Preset.progressiveTranscription
        return SpeechTranscriber(locale: locale, transcriptionOptions: p.transcriptionOptions,
                                 reportingOptions: p.reportingOptions.union([.alternativeTranscriptions]),
                                 attributeOptions: p.attributeOptions.union([.transcriptionConfidence]))
    }

    /// Doubts in one final result: where the alternatives differ, and low-confidence words.
    static func unsure(in r: SpeechTranscriber.Result) -> [Unsure] {
        let best = String(r.text.characters)
        let runs = r.text.runs.map { run in
            (text: String(r.text[run.range].characters), confidence: run[AttributeScopes.SpeechAttributes.ConfidenceAttribute.self])
        }
        return UnsureDiff.stretches(best: best, alternatives: r.alternatives.map { String($0.characters) },
                                    confidences: UnsureDiff.wordConfidences(best: best, runs: runs))
    }

    init(locale: Locale) {
        self.locale = locale
        (raw, rawIn) = AsyncStream.makeStream(of: AVAudioPCMBuffer.self, bufferingPolicy: .unbounded)
    }

    func begin(inputFormat: AVAudioFormat, hints: [String]) {
        let raw = raw, locale = locale
        work = Task.detached(priority: .userInitiated) { [weak self] in
            let transcriber = Self.makeModule(locale: locale)
            let context = AnalysisContext()
            if !hints.isEmpty { context.contextualStrings[.general] = hints }
            let analyzer = SpeechAnalyzer(modules: [transcriber], options: Self.options)
            guard let format = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [transcriber],
                                                                             considering: inputFormat) else { return ("", []) }
            let (input, feed) = AsyncStream.makeStream(of: AnalyzerInput.self)

            // Collect results: finalized segments accumulate, the volatile tail is replaced as it changes.
            let results = Task { () -> (String, [Unsure]) in
                var final = "", volatile = ""
                var unsure: [Unsure] = []
                do {
                    for try await r in transcriber.results {
                        let text = String(r.text.characters)
                        if r.isFinal { final += text; volatile = ""; unsure += Self.unsure(in: r) } else { volatile = text }
                        self?.onPartial?((final + volatile).trimmingCharacters(in: .whitespaces))
                    }
                } catch { Log.info("transcriber results ended: \(error.localizedDescription)") }
                return ((final + volatile).trimmingCharacters(in: .whitespacesAndNewlines), UnsureDiff.limit(unsure))
            }
            do {
                try await analyzer.setContext(context)
                try await analyzer.prepareToAnalyze(in: format)
                try await analyzer.start(inputSequence: input)
            } catch {
                Log.info("SpeechAnalyzer start failed: \(error.localizedDescription)")
                results.cancel()
                return ("", [])
            }
            let converter = BufferConverter(from: inputFormat, to: format)
            for await buffer in raw {
                if let out = converter.convert(buffer) { feed.yield(AnalyzerInput(buffer: out)) }
            }
            feed.finish()
            try? await analyzer.finalizeAndFinishThroughEndOfInput()
            return await results.value
        }
    }

    func append(_ buffer: AVAudioPCMBuffer) {
        if let copy = buffer.copy() as? AVAudioPCMBuffer { rawIn.yield(copy) }
    }

    func finish() async -> String {
        rawIn.finish()
        let (text, unsure) = await work?.value ?? ("", [])
        lastUnsure = unsure
        return text
    }

    func cancel() {
        rawIn.finish()
        work?.cancel()
        onPartial = nil
    }
}

/// Stateful sample-rate/format conversion across consecutive buffers.
final class BufferConverter {
    private let converter: AVAudioConverter?
    private let to: AVAudioFormat

    init(from: AVAudioFormat, to: AVAudioFormat) {
        self.to = to
        converter = from == to ? nil : AVAudioConverter(from: from, to: to)
    }

    func convert(_ buffer: AVAudioPCMBuffer) -> AVAudioPCMBuffer? {
        guard let converter else { return buffer }
        let ratio = to.sampleRate / buffer.format.sampleRate
        let capacity = AVAudioFrameCount(Double(buffer.frameLength) * ratio + 64)
        guard let out = AVAudioPCMBuffer(pcmFormat: to, frameCapacity: capacity) else { return nil }
        var consumed = false
        var error: NSError?
        converter.convert(to: out, error: &error) { _, status in
            if consumed { status.pointee = .noDataNow; return nil }
            consumed = true
            status.pointee = .haveData
            return buffer
        }
        return error == nil && out.frameLength > 0 ? out : nil
    }
}
