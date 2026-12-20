import Foundation
import os

enum Log {
    private static let logger = Logger(subsystem: "dev.sloptranslate.app", category: "app")
    static let fileURL = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Logs/slopTranslate.log")
    private static let queue = DispatchQueue(label: "log")
    /// The offline unit checks switch the file off so they never write into the live app's log.
    nonisolated(unsafe) static var toFile = true

    static func info(_ msg: String) { logger.info("\(msg, privacy: .public)"); append("info", msg) }
    static func error(_ msg: String) { logger.error("\(msg, privacy: .public)"); append("error", msg) }

    /// Plain-text log for debugging live runs. Never receives transcripts' secrets or the API key. Capped at 1 MB.
    private static func append(_ level: String, _ msg: String) {
        guard toFile else { return }
        queue.async {
            let line = "\(ISO8601DateFormatter().string(from: Date())) [\(level)] \(msg)\n"
            let fm = FileManager.default
            if let size = try? fm.attributesOfItem(atPath: fileURL.path)[.size] as? Int, size > 1_000_000 {
                try? fm.removeItem(at: fileURL)
            }
            if let h = try? FileHandle(forWritingTo: fileURL) {
                h.seekToEndOfFile(); h.write(Data(line.utf8)); try? h.close()
            } else {
                try? Data(line.utf8).write(to: fileURL)
            }
        }
    }
}

/// Monotonic milliseconds since `start`.
struct Stopwatch {
    private let start = DispatchTime.now().uptimeNanoseconds
    var ms: Int { Int((DispatchTime.now().uptimeNanoseconds - start) / 1_000_000) }
}
