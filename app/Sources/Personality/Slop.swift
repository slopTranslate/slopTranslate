import Foundation

/// The slop in what you said, from slopcore's `slop_score` (pure, well under 1 ms).
struct SlopScore: Decodable, Equatable {
    struct Span: Decodable, Equatable { let start: Int; let end: Int; let kind: String }
    var score: Int
    var fillers: [String: Int]
    var removedWords: Int
    var spans: [Span]

    enum CodingKeys: String, CodingKey { case score, fillers, removedWords = "removed_words", spans }
    static let zero = SlopScore(score: 0, fillers: [:], removedWords: 0, spans: [])

    /// Kinds that drip away in the morph. "vague" ("kinda", "sort of") stays: it still carries meaning.
    static let dripKinds: Set<String> = ["filler", "restart", "repeat", "audience", "swear", "hype"]

    var swore: Bool { spans.contains { $0.kind == "swear" } }
}

enum Slop {
    /// Scores `said`. Without the Rust engine (fallback build) a tiny Swift list stands in.
    static func score(_ said: String) -> SlopScore {
        let trimmed = said.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return .zero }
        if let hit = cache[said] { return hit }
        let s = engineScore(said) ?? fallbackScore(said)
        if cache.count > 2000 { cache.removeAll() }
        cache[said] = s
        return s
    }
    nonisolated(unsafe) private static var cache: [String: SlopScore] = [:]

    /// Per word of `words` (whitespace-split, joined by single spaces): the span kind covering it, if it drips.
    /// A word drips when a drip-kind span covers at least half of its letters ("uh," with span "uh" drips).
    static func dripKinds(_ words: [String], _ score: SlopScore) -> [String?] {
        guard !score.spans.isEmpty else { return Array(repeating: nil, count: words.count) }
        var out: [String?] = [], offset = 0
        for w in words {
            let len = w.unicodeScalars.count
            let letters = w.unicodeScalars.filter { CharacterSet.alphanumerics.contains($0) }.count
            var kind: String?
            for sp in score.spans where SlopScore.dripKinds.contains(sp.kind) {
                let lo = max(sp.start, offset), hi = min(sp.end, offset + len)
                guard hi > lo else { continue }
                let covered = w.unicodeScalars.enumerated().filter { $0.offset >= lo - offset && $0.offset < hi - offset
                    && CharacterSet.alphanumerics.contains($0.element) }.count
                if covered * 2 >= max(letters, 1) { kind = sp.kind; break }
            }
            out.append(kind)
            offset += len + 1
        }
        return out
    }

    /// Whitespace-split words of `said`, with the drip flag for each: what the Slop Report and the streamer overlay
    /// strike through.
    static func struck(_ said: String) -> [(word: String, slop: Bool)] {
        let words = said.split(whereSeparator: \.isWhitespace).map(String.init)
        let kinds = dripKinds(words, score(words.joined(separator: " ")))
        return zip(words, kinds).map { ($0, $1 != nil) }
    }

    /// Normalized: lowercase letters, digits and single spaces ("Chat, watch this!" -> "chat watch this").
    static func normalized(_ s: String) -> String {
        let mapped = s.lowercased().unicodeScalars.map { CharacterSet.alphanumerics.contains($0) ? Character($0) : " " }
        return String(mapped).split(separator: " ").joined(separator: " ")
    }

    private static func engineScore(_ said: String) -> SlopScore? {
        #if SLOPCORE
        guard let body = try? JSONEncoder().encode(["said": said]) else { return nil }
        let input = String(decoding: body, as: UTF8.self)
        guard let ptr = input.withCString({ slop_score($0) }) else { return nil }
        defer { slop_free(ptr) }
        return try? JSONDecoder().decode(SlopScore.self, from: Data(String(cString: ptr).utf8))
        #else
        return nil
        #endif
    }

    /// Fallback build only: the commonest fillers, word-exact.
    private static func fallbackScore(_ said: String) -> SlopScore {
        let list: [String: String] = ["uh": "filler", "um": "filler", "erm": "filler", "bro": "filler", "basically": "filler",
                                      "literally": "filler", "chat": "audience", "yo": "filler"]
        var spans: [SlopScore.Span] = [], fillers: [String: Int] = [:], offset = 0, total = 0
        for w in said.split(separator: " ", omittingEmptySubsequences: false).map(String.init) {
            let n = normalized(w)
            if !n.isEmpty { total += 1 }
            if let k = list[n] {
                spans.append(.init(start: offset, end: offset + w.unicodeScalars.count, kind: k))
                fillers[n, default: 0] += 1
            }
            offset += w.unicodeScalars.count + 1
        }
        return SlopScore(score: total == 0 ? 0 : spans.count * 100 / total, fillers: fillers, removedWords: spans.count, spans: spans)
    }
}
