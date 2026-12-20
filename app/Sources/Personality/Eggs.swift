import Foundation

/// The rare lines the done state can say instead of "Pasted". Each has its own cooldown, and the repeatable ones
/// also keep an hour from any other, so none of them turns into a tic.
enum Egg: String, Equatable, CaseIterable {
    case cracked100, streamerUnlocked, certified, swear, chat

    var line: String {
        switch self {
        case .cracked100: "Cracked prompter"
        case .streamerUnlocked: "Streamer mode unlocked"
        case .certified: "certified slop. unslopped anyway."
        case .swear: "noted. translated politely."
        case .chat: "chat can’t hear you. I can."
        }
    }
    /// A quieter second half, after a dot.
    var detail: String? {
        switch self {
        case .cracked100: "100 prompts unslopped"
        case .streamerUnlocked: "it’s in the menu"
        default: nil
        }
    }
    /// The one-shot moments hold a little longer.
    var hold: Double { self == .cracked100 || self == .streamerUnlocked ? 2.8 : 2.0 }

    /// nil = once ever.
    fileprivate var cooldown: TimeInterval? {
        switch self {
        case .cracked100, .streamerUnlocked: nil
        case .certified: 6 * 3600
        case .swear, .chat: 24 * 3600
        }
    }
}

/// Small persisted state for the personality layer (UserDefaults, `pers.*` keys): prompt count, egg clocks,
/// Streamer mode. Previews never read or write it.
@MainActor
enum Personality {
    private static let d = UserDefaults.standard
    static let milestone = 100

    /// Prompts pasted so far. Seeded once from History, so people who used the app before this still count.
    static var promptCount: Int {
        get {
            if d.object(forKey: "pers.promptCount") == nil { d.set(HistoryStore.shared.entries.count, forKey: "pers.promptCount") }
            return d.integer(forKey: "pers.promptCount")
        }
        set { d.set(newValue, forKey: "pers.promptCount") }
    }
    static var streamerUnlocked: Bool {
        get { d.bool(forKey: "pers.streamerUnlocked") } set { d.set(newValue, forKey: "pers.streamerUnlocked") }
    }
    static var streamerOn: Bool {
        get { d.bool(forKey: "pers.streamerOn") } set { d.set(newValue, forKey: "pers.streamerOn") }
    }
    private static func last(_ e: Egg) -> Date? { d.object(forKey: "pers.egg.\(e.rawValue)") as? Date }

    /// Pure: which egg (if any) this prompt earns. `history` gives the clocks; previews pass their own.
    static func pick(said: String, score: SlopScore, count: Int, unlocked: Bool,
                     last: (Egg) -> Date?, now: Date = Date()) -> Egg? {
        let n = Slop.normalized(said)
        if count >= milestone, last(.cracked100) == nil { return .cracked100 }
        if !unlocked, n.contains("chat watch this") { return .streamerUnlocked }
        let anyRecent = Egg.allCases.compactMap(last).contains { now.timeIntervalSince($0) < 3600 }
        func ready(_ e: Egg) -> Bool {
            guard !anyRecent else { return false }
            guard let t = last(e) else { return true }
            return e.cooldown.map { now.timeIntervalSince(t) >= $0 } ?? false
        }
        if score.score >= 95, ready(.certified) { return .certified }
        if score.swore, ready(.swear) { return .swear }
        let saidChat = score.spans.contains { $0.kind == "audience" }
            && (score.fillers.keys.contains { $0.contains("chat") } || n.hasPrefix("chat ") || n.contains(" chat"))
        if saidChat, ready(.chat) { return .chat }
        return nil
    }

    /// Called once per pasted prompt (live only): counts it, picks an egg, records it so it doesn't repeat.
    /// `eligible` = a real rewrite that isn't the first-ever one (that moment has its own line).
    static func didPaste(said: String, score: SlopScore, eligible: Bool) -> Egg? {
        promptCount += 1
        guard eligible else { return nil }
        let egg = pick(said: said, score: score, count: promptCount, unlocked: streamerUnlocked, last: last)
        if let egg {
            d.set(Date(), forKey: "pers.egg.\(egg.rawValue)")
            if egg == .streamerUnlocked { streamerUnlocked = true }
        }
        return egg
    }
}
