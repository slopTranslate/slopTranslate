import Foundation

/// Built-in Swift engine used until libslopcore.a is linked. Same contract, much smaller brain:
/// keyword routing, one generic translator prompt, a tiny vibe dictionary for the "+terms" flash.
struct FallbackEngine: PromptEngine {
    let name = "swift-fallback"

    private static let domains: [(id: String, triggers: [String])] = [
        ("game-dev", ["game", "unity", "godot", "unreal", "jump", "player", "enemy", "sprite", "celeste", "platformer", "level"]),
        ("web-design", ["landing", "website", "page", "hero", "button", "css", "tailwind", "animation", "premium", "font", "layout"]),
        ("coding", ["bug", "error", "function", "refactor", "api", "test", "crash", "endpoint", "database", "build", "fix"]),
        ("image-gen", ["image", "photo", "picture", "illustration", "render", "midjourney", "portrait"]),
        ("video-gen", ["video", "clip", "shot", "camera", "scene", "footage"]),
        ("music", ["song", "beat", "track", "melody", "lyrics", "suno", "verse", "chorus"]),
        ("writing", ["email", "essay", "post", "tweet", "article", "copy", "blog"]),
    ]

    private static let targets: [(id: String, hints: [String])] = [
        ("coding-agent", ["cursor", "vscode", "todesktop", "terminal", "iterm", "ghostty", "warp", "zed", "xcode", "windsurf", "codex"]),
        ("chat", ["chatgpt", "claude", "openai", "gemini"]),
        ("image", ["midjourney", "ideogram", "krea"]),
        ("video", ["runway", "pika", "sora", "flow"]),
        ("music", ["suno", "udio"]),
    ]

    /// vague words -> expert terms the flash can teach.
    private static let vocabulary = [
        "coyote time", "jump buffer", "variable jump height", "fall gravity", "apex hang", "screen shake", "hit stop",
        "easing", "spring physics", "visual hierarchy", "whitespace", "type scale", "micro-interaction",
        "repro steps", "acceptance criteria", "edge cases", "regression test", "root cause",
        "rim light", "shallow depth of field", "golden hour", "dolly shot", "tempo", "bpm", "call to action",
    ]

    func buildRequest(_ input: EngineInput) throws -> EngineRequest {
        let said = input.transcript.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !said.isEmpty else { throw EngineError(message: "empty transcript") }
        let haystack = [said, input.context.windowTitle ?? "", input.context.url ?? ""].joined(separator: " ").lowercased()
        let scored = Self.domains
            .map { d in (d.id, d.triggers.filter { haystack.contains($0) }.count) }
            .filter { $0.1 > 0 }
            .sorted { $0.1 > $1.1 }
        let domains = scored.isEmpty ? ["general"] : scored.prefix(2).map(\.0)
        let appKey = [input.context.bundleID ?? "", input.context.appName ?? "", input.context.url ?? ""].joined(separator: " ").lowercased()
        let target = Self.targets.first { t in t.hints.contains { appKey.contains($0) } }?.id ?? "chat"
        return EngineRequest(system: system(mode: input.mode, domains: domains, target: target),
                             user: user(said: said, context: input.context),
                             domains: domains, target: target, maxTokens: input.mode == .expand ? 1400 : 900)
    }

    func termsAdded(said: String, output: String, domains: [String]) -> [String] {
        let s = said.lowercased(), o = output.lowercased()
        return Self.vocabulary.filter { o.contains($0) && !s.contains($0) }.prefix(4).map { $0 }
    }

    /// No guard in the Swift fallback: the Rust engine owns those rules.
    func check(said: String, output: String, request: EngineRequest, context: String) -> [String] { [] }

    private func system(mode: Mode, domains: [String], target: String) -> String {
        let job: String
        switch mode {
        case .literal: job = "Clean up grammar, punctuation and filler words only. Keep the user's wording and meaning. Do not add anything."
        case .sharpen: job = """
            Rewrite the request as a precise expert prompt. Replace vague words with the terms an expert in \
            \(domains.joined(separator: " and ")) would use. Keep the exact scope: never add features or requirements \
            the user did not ask for. If you must assume something, state it in one short line starting with "Assumption:".
            """
        case .expand: job = """
            Turn the request into a complete expert brief for \(domains.joined(separator: " and ")): goal, concrete \
            requirements in expert vocabulary, constraints, and how to verify the result. Mark anything you inferred as an assumption.
            """
        }
        return """
        You translate a sloppy spoken request into the prompt the user meant to write. The prompt goes to: \(target).
        \(job)
        Write in the user's voice, addressed to the tool, as plain text. Output only the prompt, no preamble, no quotes.
        """
    }

    private func user(said: String, context: AppContext) -> String {
        var lines = ["Spoken request: \(said)"]
        if let app = context.appName { lines.append("App: \(app)") }
        if let title = context.windowTitle, !title.isEmpty { lines.append("Window: \(title)") }
        if let url = context.url { lines.append("URL: \(url)") }
        if let p = context.project {
            lines.append("Project: \((p.root as NSString).lastPathComponent) (\(p.stackHints.joined(separator: ", ")))")
        }
        if let sel = context.selectedText, !sel.isEmpty { lines.append("Selected text:\n\(sel.prefix(2000))") }
        return lines.joined(separator: "\n")
    }
}
