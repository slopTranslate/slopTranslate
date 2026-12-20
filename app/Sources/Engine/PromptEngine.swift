import Foundation

/// Rewrite strength. Raw values match the engine's `mode` field.
enum Mode: String, CaseIterable, Codable, Identifiable {
    case literal, sharpen, expand
    var id: String { rawValue }
    var title: String { rawValue.capitalized }
}

/// What the app knows about where the user is speaking into. Encodes to the engine's `context` JSON.
struct AppContext: Codable, Equatable {
    struct Project: Codable, Equatable {
        var root: String
        var stackHints: [String]
        enum CodingKeys: String, CodingKey { case root, stackHints = "stack_hints" }
    }
    var appName: String?
    var bundleID: String?
    var windowTitle: String?
    var url: String?
    var selectedText: String?
    var project: Project?
    /// The personal dictionary (fixes and terms), oldest first. Nil = omitted; the engine picks what matters.
    var dictionary: [DictionaryTerm]? = nil
    /// Stretches speech-to-text doubted, with its alternatives. Nil = omitted; the engine uses those in the transcript.
    var unsure: [Unsure]? = nil
    enum CodingKeys: String, CodingKey {
        case appName = "app_name", bundleID = "bundle_id", windowTitle = "window_title"
        case url, selectedText = "selected_text", project, dictionary, unsure
    }
}

/// One earlier result in the same app, for follow-ups ("make it bigger"). Engine shape: `recent[]`.
struct RecentItem: Codable, Equatable {
    var said: String
    var output: String
    var domains: [String]
    var kind: String?
    var ageS: Double
    enum CodingKeys: String, CodingKey { case said, output, domains, kind, ageS = "age_s" }
}

struct EngineInput: Codable {
    var transcript: String
    var mode: Mode
    var context: AppContext
    /// Last up to 3 results from the same app within 10 minutes, newest first. Empty = omitted.
    var recent: [RecentItem] = []
    /// Route gate (as_said / clean / translate). Nil = engine default (on); false = always translate.
    var gate: Bool? = nil

    enum CodingKeys: String, CodingKey { case transcript, mode, context, recent, gate }
    func encode(to e: Encoder) throws {
        var c = e.container(keyedBy: CodingKeys.self)
        try c.encode(transcript, forKey: .transcript)
        try c.encode(mode, forKey: .mode)
        try c.encode(context, forKey: .context)
        if !recent.isEmpty { try c.encode(recent, forKey: .recent) }
        if let gate { try c.encode(gate, forKey: .gate) }
    }
}

/// A ready-to-send chat request plus routing info for the UI.
struct EngineRequest: Codable {
    var system: String
    var user: String
    var domains: [String]
    var target: String
    var maxTokens: Int?
    /// v2 fields (absent from the Swift fallback): detected kind, precision ask, follow-up used.
    var kind: String? = nil
    var mode: String? = nil
    var precision: Bool? = nil
    var followUp: Bool? = nil
    /// Route gate: "as_said" (paste `asSaid`, no model call), "clean" (talk: the user's words, cleaned), "translate"
    /// (a request: the cleaned words plus what `plus` says). Nil = translate.
    var route: String? = nil
    var routeReason: String? = nil
    var asSaid: String? = nil
    /// False: nothing was asked, so the guard rejects an output that invents a request.
    var asks: Bool? = nil
    /// What goes on top of the user's cleaned words: "none" (the base), "line" (one expert line), "brief" (Tryhard),
    /// "format" (image, video, music prompt or a message to a person). Nil from older engines.
    var plus: String? = nil
    enum CodingKeys: String, CodingKey {
        case system, user, domains, target, maxTokens = "max_tokens", kind, mode, precision, followUp = "follow_up"
        case route, routeReason = "route_reason", asSaid = "as_said", asks, plus
    }
}

struct EngineError: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

/// The brain: pure, synchronous, no network. Implemented by the Rust slopcore (C ABI) or a Swift fallback.
protocol PromptEngine {
    var name: String { get }
    func buildRequest(_ input: EngineInput) throws -> EngineRequest
    func termsAdded(said: String, output: String, domains: [String]) -> [String]
    /// Pre-paste guard: corrections to send back once, empty = paste as is.
    func check(said: String, output: String, request: EngineRequest, context: String) -> [String]
    /// Deterministic tidy of the model's text before the paste (sentence starts, spaces; code untouched).
    func tidy(_ text: String, request: EngineRequest) -> String
    /// Word swaps the user made inside a paste (`pasted` vs the field's value `now`). Empty = nothing learned.
    func learn(pasted: String, now: String) -> [DictionaryTerm]
    /// False: this engine can't learn, so the app never reads the field after a paste.
    var canLearn: Bool { get }
}

extension PromptEngine {
    /// Engines without a tidy paste the model's text as is.
    func tidy(_ text: String, request: EngineRequest) -> String { text }
    /// Engines without slop_learn (the Swift fallback) learn nothing.
    func learn(pasted: String, now: String) -> [DictionaryTerm] { [] }
    var canLearn: Bool { false }
}

extension AppContext {
    /// What the guard counts as "said" besides the transcript: selection, window title, URL (same as the CLI).
    var guardText: String { [selectedText, windowTitle, url].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: "\n") }
}

enum Engines {
    /// The Rust engine when linked (`-D SLOPCORE`), else the built-in Swift prompt.
    static func make() -> PromptEngine {
        #if SLOPCORE
        return RustEngine()
        #else
        return FallbackEngine()
        #endif
    }
}
