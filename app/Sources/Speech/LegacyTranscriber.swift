import AVFoundation
import Speech
import Synchronization

/// Fallback: SFSpeechRecognizer, on-device when the locale supports it. Needs Speech Recognition permission.
final class LegacyTranscriber: Transcriber {
    let backend = "SFSpeechRecognizer"
    var onPartial: ((String) -> Void)?

    private let recognizer: SFSpeechRecognizer?
    private let request = SFSpeechAudioBufferRecognitionRequest()
    private var task: SFSpeechRecognitionTask?
    private final class Result: Sendable {
        struct State {
            var latest = ""
            var done: CheckedContinuation<String, Never>?
            var finished = false
        }
        let state = Mutex(State())

        func complete() {
            state.withLock {
                $0.finished = true
                $0.done?.resume(returning: $0.latest.trimmingCharacters(in: .whitespacesAndNewlines))
                $0.done = nil
            }
        }
    }
    private let result = Result()

    init(locale: Locale) {
        recognizer = SFSpeechRecognizer(locale: locale) ?? SFSpeechRecognizer(locale: Locale(identifier: "en_US"))
    }

    func begin(inputFormat: AVAudioFormat, hints: [String]) {
        Permission.ensureLegacySpeechAuthorization()
        guard let recognizer, recognizer.isAvailable else { return }
        request.shouldReportPartialResults = true
        request.requiresOnDeviceRecognition = recognizer.supportsOnDeviceRecognition
        request.addsPunctuation = true
        request.contextualStrings = hints
        task = recognizer.recognitionTask(with: request) { [weak self] result, error in
            guard let self else { return }
            if let result {
                let text = result.bestTranscription.formattedString
                self.result.state.withLock { $0.latest = text }
                self.onPartial?(text)
                if result.isFinal { self.result.complete() }
            }
            if error != nil { self.result.complete() }
        }
    }

    func append(_ buffer: AVAudioPCMBuffer) { request.append(buffer) }

    func finish() async -> String {
        request.endAudio()
        if task == nil { return "" }
        return await withCheckedContinuation { c in
            result.state.withLock {
                if $0.finished { c.resume(returning: $0.latest) } else { $0.done = c }
            }
            // Never hang the pipeline on a recognizer that doesn't report a final result.
            DispatchQueue.global().asyncAfter(deadline: .now() + 2) { [result] in result.complete() }
        }
    }

    func cancel() { task?.cancel(); onPartial = nil }

}
