import Foundation

/// The week in slop, computed from History (`said` is kept for every entry), so there is nothing extra to store.
struct SlopStats: Equatable {
    var start: Date
    var end: Date
    var prompts: Int
    /// Word-weighted share of slop across the week's prompts, 0-100.
    var slopPercent: Int
    var wordsCut: Int
    var termsAdded: Int
    var topFillers: [(phrase: String, count: Int)]
    /// The biggest glow-up: the sloppiest thing said that still came out with expert terms.
    var mostCracked: HistoryEntry?

    static func == (a: SlopStats, b: SlopStats) -> Bool {
        a.prompts == b.prompts && a.slopPercent == b.slopPercent && a.wordsCut == b.wordsCut
            && a.topFillers.map(\.phrase) == b.topFillers.map(\.phrase) && a.mostCracked?.id == b.mostCracked?.id
    }

    var topFiller: (phrase: String, count: Int)? { topFillers.first }

    /// The last 7 days up to `now`. Raw and fallback entries count as prompts; slop counts only what was rewritten.
    static func week(_ entries: [HistoryEntry], now: Date = Date()) -> SlopStats {
        let start = Calendar.current.startOfDay(for: now.addingTimeInterval(-6 * 86_400))
        let week = entries.filter { $0.date >= start && $0.date <= now.addingTimeInterval(60) }
        var words = 0, weighted = 0, cut = 0, fillers: [String: Int] = [:]
        var best: (HistoryEntry, Int)?
        for e in week {
            let s = Slop.score(e.said)
            let n = e.said.split(whereSeparator: \.isWhitespace).count
            words += n; weighted += s.score * n; cut += s.removedWords
            for (k, v) in s.fillers { fillers[k, default: 0] += v }
            let glow = s.score + 8 * min(e.terms.count, 4)
            if !e.fellBack, e.mode != "raw", s.score > 0, glow > (best?.1 ?? 0) { best = (e, glow) }
        }
        let top = fillers.sorted { $0.value != $1.value ? $0.value > $1.value : $0.key < $1.key }
            .prefix(5).map { (phrase: $0.key, count: $0.value) }
        return SlopStats(start: start, end: now, prompts: week.count, slopPercent: words == 0 ? 0 : weighted / words,
                         wordsCut: cut, termsAdded: Set(week.flatMap(\.terms)).count, topFillers: top, mostCracked: best?.0)
    }

    var range: String {
        let f = DateFormatter()
        f.setLocalizedDateFormatFromTemplate("MMM d")
        return "\(f.string(from: start)) – \(f.string(from: end))"
    }
}
