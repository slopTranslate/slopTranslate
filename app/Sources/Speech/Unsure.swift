import Foundation

/// A stretch of the transcript speech-to-text doubted: what it wrote (`heard`) and what else it might have been
/// (`also`, max 2; empty when only the confidence was low). Engine shape: `context.unsure[]`.
struct Unsure: Codable, Equatable {
    var heard: String
    var also: [String]
}

/// Pure: turns a recognizer's best text plus its alternatives (and per-word confidence) into `Unsure` stretches.
/// Words compare case-insensitively with punctuation ignored. Never sees anything but the transcript itself.
enum UnsureDiff {
    static let maxWords = 3
    static let maxAlso = 2
    static let maxPerTranscript = 6
    static let lowConfidence = 0.5

    /// A word as written and as compared.
    struct Word: Equatable { let text: String; let key: String }

    static func words(_ s: String) -> [Word] {
        s.split(whereSeparator: \.isWhitespace).compactMap { raw in
            let text = String(raw).trimmingCharacters(in: .punctuationCharacters.union(.symbols))
            let key = String(String.UnicodeScalarView(text.lowercased().unicodeScalars.filter {
                !CharacterSet.punctuationCharacters.contains($0)
            }))
            return key.isEmpty ? nil : Word(text: text, key: key)
        }
    }

    /// Where `alt` replaces 1-3 words of `best` with 1-3 other words: the best-word range and the alternative's words.
    static func hunks(best: [Word], alt: [Word]) -> [(range: Range<Int>, also: String)] {
        let n = best.count, m = alt.count
        guard n > 0, m > 0, n * m <= 40_000 else { return [] }
        // LCS table on keys, then walk it into replace hunks.
        var lcs = Array(repeating: Array(repeating: 0, count: m + 1), count: n + 1)
        for i in stride(from: n - 1, through: 0, by: -1) {
            for j in stride(from: m - 1, through: 0, by: -1) {
                lcs[i][j] = best[i].key == alt[j].key ? lcs[i + 1][j + 1] + 1 : max(lcs[i + 1][j], lcs[i][j + 1])
            }
        }
        var out: [(Range<Int>, String)] = []
        var i = 0, j = 0, bi = 0, aj = 0
        func close() {
            let b = bi..<i, a = aj..<j
            if (1...maxWords).contains(b.count), (1...maxWords).contains(a.count) {
                out.append((b, alt[a].map(\.text).joined(separator: " ")))
            }
        }
        while i < n || j < m {
            if i < n, j < m, best[i].key == alt[j].key {
                close()
                i += 1; j += 1
                bi = i; aj = j
            } else if j < m, i == n || lcs[i][j + 1] >= lcs[i + 1][j] {
                j += 1
            } else {
                i += 1
            }
        }
        close()
        return out
    }

    /// One recognizer result: diff the best text against each alternative, then add low-confidence words
    /// (`confidences`: one value per word of `best`, nil when unknown) that no alternative already covers.
    static func stretches(best: String, alternatives: [String], confidences: [Double?] = []) -> [Unsure] {
        let b = words(best)
        var order: [Range<Int>] = [], also: [Range<Int>: [String]] = [:]
        for alt in alternatives {
            for h in hunks(best: b, alt: words(alt)) {
                if also[h.range] == nil { order.append(h.range); also[h.range] = [] }
                if also[h.range]!.count < maxAlso, !also[h.range]!.contains(where: { $0.lowercased() == h.also.lowercased() }) {
                    also[h.range]!.append(h.also)
                }
            }
        }
        var covered = Set(order.flatMap { Array($0) })
        // Low-confidence words, consecutive ones joined into one stretch of at most 3.
        var low: [Range<Int>] = []
        var k = 0
        while k < b.count {
            guard k < confidences.count, let c = confidences[k], c < lowConfidence, !covered.contains(k) else { k += 1; continue }
            var e = k + 1
            while e < b.count, e - k < maxWords, e < confidences.count, let c2 = confidences[e], c2 < lowConfidence, !covered.contains(e) { e += 1 }
            low.append(k..<e)
            covered.formUnion(k..<e)
            k = e
        }
        let all = (order + low).sorted { $0.lowerBound < $1.lowerBound }
        return all.map { r in Unsure(heard: b[r].map(\.text).joined(separator: " "), also: also[r] ?? []) }
    }

    /// Per-transcript cap and dedupe (same heard, case-insensitive): stretches with alternatives first.
    static func limit(_ list: [Unsure]) -> [Unsure] {
        var seen = Set<String>(), out: [Unsure] = []
        for u in list.filter({ !$0.also.isEmpty }) + list.filter({ $0.also.isEmpty }) where seen.insert(u.heard.lowercased()).inserted {
            out.append(u)
        }
        return Array(out.prefix(maxPerTranscript))
    }

    /// Spreads per-run confidences over the words of `best`: `runs` are (text, confidence) pieces in order.
    /// A word takes the lowest confidence of any run it touches.
    static func wordConfidences(best: String, runs: [(text: String, confidence: Double?)]) -> [Double?] {
        // Character offset of each run, then of each whitespace-separated token that survives `words`.
        var spans: [(Range<Int>, Double?)] = [], at = 0
        for r in runs { let n = r.text.count; spans.append((at..<(at + n), r.confidence)); at += n }
        var out: [Double?] = [], pos = 0
        let chars = Array(best)
        while pos < chars.count {
            while pos < chars.count, chars[pos].isWhitespace { pos += 1 }
            let start = pos
            while pos < chars.count, !chars[pos].isWhitespace { pos += 1 }
            guard pos > start, !words(String(chars[start..<pos])).isEmpty else { continue }
            let mine = spans.filter { $0.0.overlaps(start..<pos) }.compactMap(\.1)
            out.append(mine.min())
        }
        return out
    }
}
