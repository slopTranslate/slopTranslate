import Foundation

/// Contextual strings for the recognizer, so "coyote time", "hit-stop" and "Tailwind" are heard right.
/// Built at key down from memory only (no engine call, no file read): microseconds, capped at 100.
/// Sources, in priority order: brand names, the user's own dictionary (newest first, up to 40), terms this user already learned, the project's stack, then the
/// vocabulary of the domains this app implies (pack `apps`, plus the domains recent dictations in this app routed to).
enum VocabHints {
    static let cap = 100
    /// Dictionary words get at most this many slots, so pack vocabulary still fits.
    static let dictionaryCap = 40

    static func make(bundleID: String?, url: String? = nil, history: [HistoryEntry], stack: [String] = [], dictionary: [String] = [],
                     base: [String] = Pipeline.speechHints, vocab: [String: [String]] = PackVocab.terms,
                     apps: [String: [String]] = PackVocab.apps) -> [String] {
        var out: [String] = [], seen = Set<String>()
        func add(_ s: String) {
            let t = s.trimmingCharacters(in: .whitespaces)
            guard !t.isEmpty, t.count <= 40, out.count < cap, seen.insert(t.lowercased()).inserted else { return }
            out.append(t)
        }
        base.forEach(add)
        dictionary.prefix(dictionaryCap).forEach(add)
        HistoryEntry.learnedTerms(history, limit: 25).forEach(add)
        stack.prefix(10).forEach(add)

        // Domains: the app's own packs first, then where this app's recent dictations went, then the user's usual ones.
        let b = bundleID?.lowercased() ?? "", host = url.flatMap { URL(string: $0)?.host?.lowercased() } ?? ""
        var domains: [String] = apps.filter { _, list in
            list.contains { a in (!b.isEmpty && a == b) || (!host.isEmpty && (host == a || host.hasSuffix("." + a) || a.hasPrefix(host + "/"))) }
        }.map(\.key).sorted()
        let sameApp = history.prefix(60).filter { bundleID != nil && $0.bundleID == bundleID }
        let usual = history.prefix(60)
        for e in Array(sameApp) + Array(usual) {
            for d in e.domains where d != "general" && !domains.contains(d) { domains.append(d) }
        }
        if domains.isEmpty { domains = ["coding", "web-design", "game-dev"] }  // the common case: a coding agent

        // Round-robin across domains so one big pack can't take every slot.
        let lists = domains.prefix(4).map { vocab[$0] ?? [] }
        var i = 0
        while out.count < cap, lists.contains(where: { i < $0.count }) {
            for l in lists where i < l.count { add(l[i]) }
            i += 1
        }
        return out
    }
}
