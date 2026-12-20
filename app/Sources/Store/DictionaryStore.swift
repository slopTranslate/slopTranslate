import Foundation
import Combine

/// One heard -> meant pair, the engine's `context.dictionary[]` shape. An empty `heard` is a plain term ("Cerebras").
struct DictionaryTerm: Codable, Equatable, Hashable {
    var heard: String
    var meant: String
}

/// A word the user fixed in something we pasted ("learned") or typed in Settings ("added").
struct DictionaryEntry: Codable, Identifiable, Equatable {
    enum Source: String, Codable { case learned, added }
    var id = UUID()
    var heard: String
    var meant: String
    var source: Source
    var date = Date()

    var term: DictionaryTerm { DictionaryTerm(heard: heard, meant: meant) }
    /// Same heard (case-insensitive) = same entry; a term with no heard is keyed by what it means.
    var key: String { heard.isEmpty ? "m:" + meant.lowercased() : "h:" + heard.lowercased() }
}

/// The personal dictionary as JSON in ~/Library/Application Support/slopTranslate/dictionary.json, oldest first
/// (the engine treats the last entries as the most recent). Only word pairs live here, never the text they came from.
final class DictionaryStore: ObservableObject {
    nonisolated(unsafe) static var shared = DictionaryStore(url: DictionaryStore.defaultURL)
    static let cap = 500
    static let maxLength = 60

    /// Oldest first.
    @Published private(set) var entries: [DictionaryEntry] = []
    private let url: URL
    private let queue = DispatchQueue(label: "slopTranslate.dictionary", qos: .utility)

    static var defaultURL: URL {
        let dir = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("slopTranslate", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("dictionary.json")
    }

    init(url: URL) {
        self.url = url
        if let data = try? Data(contentsOf: url) {
            let dec = JSONDecoder(); dec.dateDecodingStrategy = .iso8601
            entries = (try? dec.decode([DictionaryEntry].self, from: data)) ?? []
        }
    }

    /// Adds a pair; a newer one with the same key replaces the old (and becomes the most recent). Returns the
    /// stored entry, or nil when there is nothing to keep (no "should be", too long, or heard == meant).
    @discardableResult
    func add(heard: String, meant: String, source: DictionaryEntry.Source, date: Date = Date()) -> DictionaryEntry? {
        let ws = CharacterSet.whitespacesAndNewlines
        var h = heard.trimmingCharacters(in: ws)
        let m = meant.trimmingCharacters(in: ws)
        guard !m.isEmpty, m.count <= Self.maxLength, h.count <= Self.maxLength else { return nil }
        if h == m { h = "" }  // "Cerebras -> Cerebras" is just the term
        let e = DictionaryEntry(heard: h, meant: m, source: source, date: date)
        entries.removeAll { $0.key == e.key }
        entries.append(e)
        if entries.count > Self.cap { entries.removeFirst(entries.count - Self.cap) }
        persist()
        return e
    }

    func remove(_ id: UUID) {
        entries.removeAll { $0.id == id }
        persist()
    }

    func clear() { entries = []; persist() }

    /// Everything, oldest first, for the build request's `context.dictionary`.
    var terms: [DictionaryTerm] { entries.map(\.term) }

    /// The words it should hear right, newest first and unique (speech recognizer hints).
    var hintWords: [String] {
        var seen = Set<String>()
        return entries.reversed().map(\.meant).filter { seen.insert($0.lowercased()).inserted }
    }

    /// Waits for pending writes (tests, quit).
    func flush() { queue.sync {} }

    private func persist() {
        let enc = JSONEncoder(); enc.dateEncodingStrategy = .iso8601; enc.outputFormatting = .prettyPrinted
        let snapshot = entries, url = url
        queue.async { try? enc.encode(snapshot).write(to: url, options: .atomic) }
    }
}
