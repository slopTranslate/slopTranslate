import AVFoundation
import Speech

/// One dictation session. `append` is safe from any thread and may be called before setup finishes:
/// audio is queued, never dropped. Used identically by the live mic and the headless file test.
protocol Transcriber: AnyObject {
    var onPartial: ((String) -> Void)? { get set }
    /// Human-readable backend name for logs/tests.
    var backend: String { get }
    func begin(inputFormat: AVAudioFormat, hints: [String])
    func append(_ buffer: AVAudioPCMBuffer)
    /// Ends input and returns the final transcript.
    func finish() async -> String
    /// Stretches of the last `finish()` transcript the recognizer doubted (max 6). Words only, never logged.
    var lastUnsure: [Unsure] { get }
    func cancel()
}

enum SpeechStatus: Equatable {
    case checking, downloading(Double), ready, legacy, unavailable(String)
}

/// Picks SpeechAnalyzer (macOS 26 on-device) when its model is installed, else SFSpeechRecognizer.
@MainActor
final class SpeechService: ObservableObject {
    static let shared = SpeechService()
    @Published private(set) var status: SpeechStatus = .checking
    private(set) var locale: Locale = Locale(identifier: "en_US")

    func makeTranscriber() -> Transcriber {
        status == .ready ? AnalyzerTranscriber(locale: locale) : LegacyTranscriber(locale: locale)
    }

    /// Resolves the locale, installs the on-device model if needed, and warms it up. Safe to call repeatedly.
    func prepare() async {
        var resolved = await SpeechTranscriber.supportedLocale(equivalentTo: Locale.current)
        if resolved == nil { resolved = await SpeechTranscriber.supportedLocale(equivalentTo: Locale(identifier: "en_US")) }
        guard SpeechTranscriber.isAvailable, let loc = resolved else {
            status = .legacy
            return
        }
        locale = loc
        let probe = AnalyzerTranscriber.makeModule(locale: loc)  // the same module the sessions use
        do {
            if await AssetInventory.status(forModules: [probe]) != .installed,
               let request = try await AssetInventory.assetInstallationRequest(supporting: [probe]) {
                status = .downloading(0)
                let progress = request.progress
                let ticker = Task { @MainActor in
                    while !Task.isCancelled {
                        self.status = .downloading(progress.fractionCompleted)
                        try? await Task.sleep(for: .milliseconds(300))
                    }
                }
                defer { ticker.cancel() }
                try await request.downloadAndInstall()
            }
            // Load the model once; processLifetime retention keeps later sessions fast.
            let warm = SpeechAnalyzer(modules: [probe], options: AnalyzerTranscriber.options)
            try await warm.prepareToAnalyze(in: nil)
            await warm.cancelAndFinishNow()
            status = .ready
        } catch {
            status = .legacy
            Log.info("SpeechAnalyzer unavailable, using SFSpeechRecognizer: \(error.localizedDescription)")
        }
    }
}
