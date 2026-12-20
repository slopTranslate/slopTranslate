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

/// The brain: JSON bridge over slopcore's C ABI (engine/include/slopcore.h). Pure, synchronous, no network.
struct PromptEngine {
    let name = "slopcore"

    func buildRequest(_ input: EngineInput) throws -> EngineRequest {
        try Self.call(slop_build_request, input)
    }

    func termsAdded(said: String, output: String, domains: [String]) -> [String] {
        struct In: Encodable { let said, output: String; let domains: [String] }
        struct Out: Decodable { let terms: [String] }
        do {
            let out: Out = try Self.call(slop_terms_added, In(said: said, output: output, domains: domains))
            return out.terms
        } catch {
            NSLog("slop_terms_added: %@", error.localizedDescription)
            return []
        }
    }

    /// slopcore answers `{"error": "..."}` instead of the result on any failure; every string it returns is freed here.
    private struct Failure: Decodable { let error: String }
    private static func call<T: Decodable>(_ fn: (UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>?,
                                   _ input: some Encodable) throws -> T {
        let json = String(decoding: try JSONEncoder().encode(input), as: UTF8.self)
        guard let ptr = json.withCString(fn) else { throw EngineError(message: "slopcore returned null") }
        defer { slop_free(ptr) }
        let data = Data(String(cString: ptr).utf8)
        if let failure = try? JSONDecoder().decode(Failure.self, from: data) { throw EngineError(message: failure.error) }
        return try JSONDecoder().decode(T.self, from: data)
    }
}
