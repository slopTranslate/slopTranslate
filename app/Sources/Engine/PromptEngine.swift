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
    enum CodingKeys: String, CodingKey {
        case appName = "app_name", bundleID = "bundle_id", windowTitle = "window_title"
        case url, selectedText = "selected_text", project
    }
}

struct EngineInput: Codable {
    var transcript: String
    var mode: Mode
    var context: AppContext
}

/// A ready-to-send chat request plus routing info for the UI.
struct EngineRequest: Codable {
    var system: String
    var user: String
    var domains: [String]
    var target: String
    var maxTokens: Int?
    enum CodingKeys: String, CodingKey { case system, user, domains, target, maxTokens = "max_tokens" }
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
