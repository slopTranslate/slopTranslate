import Foundation

/// The slop drip, on release: each slop word is struck through, then drips away (a short fall that stretches and
/// fades), staggered; then the words that stay close the gaps. 0.29 s for one word, never more than 0.39 s.
/// The prompt never waits on a slow model for this: the drip runs while the model thinks, and only when the prompt
/// is already there does its first word wait for the gaps to close (at most ~0.3 s, purely visual: the paste
/// itself never waits on any animation).
struct Drip: Equatable {
    static let strike: TimeInterval = 0.07
    static let fall: TimeInterval = 0.16
    static let spread: TimeInterval = 0.10      // first to last strike
    static let maxStagger: TimeInterval = 0.035
    static let closeLag: TimeInterval = 0.08    // gaps start closing this long after the last word starts falling
    static let close: TimeInterval = 0.14
    static let delay: TimeInterval = 0.06       // after release, so the card settles first

    let start: Date
    let count: Int

    var stagger: TimeInterval { count > 1 ? min(Self.maxStagger, Self.spread / Double(count - 1)) : 0 }
    /// When slop word k (0-based, in reading order) is struck.
    func strikeAt(_ k: Int) -> Date { start.addingTimeInterval(Self.delay + Double(k) * stagger) }
    func fallAt(_ k: Int) -> Date { strikeAt(k).addingTimeInterval(Self.strike) }
    var closeAt: Date { fallAt(max(count - 1, 0)).addingTimeInterval(Self.closeLag) }
    var end: Date { count == 0 ? start : closeAt.addingTimeInterval(Self.close) }

    /// Slop words already falling at `now`: what the header counter shows.
    func ticked(_ now: Date) -> Int { (0..<count).filter { fallAt($0) <= now }.count }
}
