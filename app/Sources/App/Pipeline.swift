import Foundation

/// transcript + context -> engine request -> streamed rewrite. Shared by the live app and `--pipeline-test`.
/// Never throws: any AI failure degrades to the cleaned transcript with a note for the pill.
struct Pipeline {
    struct Output {
        var said: String
        var text: String
        var request: EngineRequest?
        var terms: [String] = []
        var fellBack = false
        var note: String?
        var engineMs = 0, firstTokenMs = -1, llmMs = 0
    }

    let engine: PromptEngine

    static let speechHints = [
        "Claude Code", "Cursor", "Codex", "ChatGPT", "Tailwind", "Next.js", "React", "SwiftUI", "TypeScript",
        "Supabase", "Vercel", "Unity", "Godot", "Celeste", "Midjourney", "Suno", "API", "CLI", "UI", "UX",
    ]

    func run(said: String, mode: Mode, context: AppContext, raw: Bool, apiKey: String?,
             baseURL: String, model: String, onDelta: @escaping (String) -> Void) async -> Output {
        let cleaned = TextCleanup.clean(said)
        var out = Output(said: said, text: cleaned)
        if raw { return out }

        let clock = Stopwatch()
        do {
            out.request = try engine.buildRequest(EngineInput(transcript: said, mode: mode, context: context))
        } catch {
            out.fellBack = true
            out.note = "Engine error, pasted your words"
            Log.error("engine: \(error.localizedDescription)")
            return out
        }
        out.engineMs = clock.ms
        guard let req = out.request else { return out }
        guard let apiKey, !apiKey.isEmpty else {
            out.fellBack = true
            out.note = "No API key, pasted your words"
            return out
        }

        let client = LLMClient(config: .init(baseURL: baseURL, model: model, apiKey: apiKey))
        do {
            let r = try await client.stream(system: req.system, user: req.user, maxTokens: req.maxTokens, onDelta: onDelta)
            guard !r.text.isEmpty else { throw EngineError(message: "empty completion") }
            out.text = r.text
            out.firstTokenMs = r.firstTokenMs
            out.llmMs = r.totalMs
            out.terms = engine.termsAdded(said: said, output: r.text, domains: req.domains)
        } catch {
            out.fellBack = true
            out.note = (error as? URLError)?.code == .notConnectedToInternet ? "Offline, pasted your words" : "AI unavailable, pasted your words"
            Log.error("llm: \(error.localizedDescription)")
        }
        return out
    }
}
