import Foundation
import Combine

struct HistoryEntry: Codable, Identifiable, Equatable {
    var id = UUID()
    var date = Date()
    var said: String
    var output: String
    var mode: String
    var app: String?
    var domains: [String]
    var terms: [String]
    var fellBack: Bool
    var latencyMs: Int
}

/// Before/after log as JSON in ~/Library/Application Support/slopTranslate/history.json (newest first, capped).
final class HistoryStore: ObservableObject {
    static let shared = HistoryStore()
    @Published private(set) var entries: [HistoryEntry] = []
    private let cap = 500
    private let url: URL = {
        let dir = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("slopTranslate", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("history.json")
    }()

    private init() {
        if let data = try? Data(contentsOf: url) {
            let dec = JSONDecoder(); dec.dateDecodingStrategy = .iso8601
            entries = (try? dec.decode([HistoryEntry].self, from: data)) ?? []
        }
    }

    var termsLearned: Int { Set(entries.flatMap(\.terms)).count }

    func add(_ e: HistoryEntry) {
        entries.insert(e, at: 0)
        if entries.count > cap { entries.removeLast(entries.count - cap) }
        persist()
    }

    func clear() { entries = []; persist() }

    private func persist() {
        let enc = JSONEncoder(); enc.dateEncodingStrategy = .iso8601; enc.outputFormatting = .prettyPrinted
        let snapshot = entries, url = url
        DispatchQueue.global(qos: .utility).async { try? enc.encode(snapshot).write(to: url, options: .atomic) }
    }
}
