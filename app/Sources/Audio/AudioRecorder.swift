import AVFoundation

/// Microphone capture. The engine is prepared at launch so `start()` on key down is near-instant;
/// every buffer goes straight to the transcriber (no gating), so the first word is never clipped.
final class AudioRecorder {
    private var engine = AVAudioEngine()
    var onBuffer: ((AVAudioPCMBuffer) -> Void)?
    /// 0...1 loudness, called on the audio thread ~20x/s.
    var onLevel: ((Float) -> Void)?

    var inputFormat: AVAudioFormat { engine.inputNode.outputFormat(forBus: 0) }
    var isRunning: Bool { engine.isRunning }

    init() {
        // A device change (AirPods in/out) stops the engine and invalidates its format: rebuild lazily.
        NotificationCenter.default.addObserver(forName: .AVAudioEngineConfigurationChange, object: nil, queue: .main) { [weak self] _ in
            guard let self, !self.engine.isRunning else { return }
            self.engine = AVAudioEngine()
            self.prepare()
        }
    }

    func prepare() {
        _ = engine.inputNode
        engine.prepare()
    }

    func start() throws {
        let input = engine.inputNode
        let format = input.outputFormat(forBus: 0)
        guard format.sampleRate > 0, format.channelCount > 0 else {
            throw EngineError(message: "No microphone input available")
        }
        input.removeTap(onBus: 0)
        input.installTap(onBus: 0, bufferSize: 1024, format: format) { [weak self] buffer, _ in
            guard let self else { return }
            self.onBuffer?(buffer)
            self.onLevel?(Self.level(buffer))
        }
        if !engine.isRunning {
            engine.prepare()
            try engine.start()
        }
    }

    func stop() {
        engine.inputNode.removeTap(onBus: 0)
        engine.stop()
    }

    static func level(_ buffer: AVAudioPCMBuffer) -> Float {
        guard let ch = buffer.floatChannelData?[0], buffer.frameLength > 0 else { return 0 }
        let n = Int(buffer.frameLength)
        var sum: Float = 0
        for i in 0..<n { sum += ch[i] * ch[i] }
        let db = 20 * log10(max(sqrt(sum / Float(n)), 1e-6))
        return min(max((db + 55) / 45, 0), 1)
    }
}
