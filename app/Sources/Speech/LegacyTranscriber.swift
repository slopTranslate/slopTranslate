import AVFoundation
import Speech

/// Fallback: SFSpeechRecognizer, on-device when the locale supports it. Needs Speech Recognition permission.
final class LegacyTranscriber: Transcriber {
    let backend = "SFSpeechRecognizer"
    var onPartial: ((String) -> Void)?

    private let recognizer: SFSpeechRecognizer?
    private let request = SFSpeechAudioBufferRecognitionRequest()
    private var task: SFSpeechRecognitionTask?
    private let lock = NSLock()
    private var latest = ""
    private var done: CheckedContinuation<String, Never>?
    private var finished = false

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
                self.lock.withLock { self.latest = text }
                self.onPartial?(text)
                if result.isFinal { self.complete() }
            }
            if error != nil { self.complete() }
        }
    }

    func append(_ buffer: AVAudioPCMBuffer) { request.append(buffer) }

    func finish() async -> String {
        request.endAudio()
        if task == nil { return "" }
        return await withCheckedContinuation { c in
            lock.withLock {
                if finished { c.resume(returning: latest) } else { done = c }
            }
            // Never hang the pipeline on a recognizer that doesn't report a final result.
            DispatchQueue.global().asyncAfter(deadline: .now() + 2) { [weak self] in self?.complete() }
        }
    }

    func cancel() { task?.cancel(); onPartial = nil }

    private func complete() {
        let (c, text): (CheckedContinuation<String, Never>?, String) = lock.withLock {
            finished = true
            defer { done = nil }
            return (done, latest)
        }
        c?.resume(returning: text.trimmingCharacters(in: .whitespacesAndNewlines))
    }
}
