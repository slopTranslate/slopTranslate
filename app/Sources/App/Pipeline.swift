import Foundation

/// transcript + context -> engine request -> streamed rewrite -> pre-paste guard (one retry) -> text to paste.
/// Shared by the live app, `--pipeline-test` and the offline unit checks.
/// Never throws and never returns a partial answer: any AI failure degrades to the cleaned transcript with a note.
struct Pipeline {
    struct Output {
        var said: String
        var text: String
        var request: EngineRequest?
        var terms: [String] = []
        var fellBack = false
        var note: String?
        var engineMs = 0, firstTokenMs = -1, llmMs = 0
        /// "Cerebras · gpt-oss-120b", "+ (failover)" when another provider answered. Nil when nothing did.
        var servedBy: String?
        /// Guard: issues on the first answer, whether the one retry ran, issues left on what is pasted.
        var guardFirst: [String] = []
        var retried = false
        var retryMs = 0
        var guardFinal: [String] = []
        var skipped: [String] = []
        /// "as_said" (no model call), "clean" (talk: your words, cleaned), "translate" (a request: your words plus); nil for raw.
        var route: String?
    }

    /// Every guard issue that means the meaning changed starts with this (engine `guard::MEANING_ISSUE`).
    static let noAskIssue = "Meaning changed"

    let engine: PromptEngine

    /// Always-on recognizer hints (brand names in their real spelling). `VocabHints` adds pack and history terms.
    static let speechHints = [
        "Claude Code", "Cursor", "Codex", "ChatGPT", "Tailwind", "Next.js", "React", "SwiftUI", "TypeScript",
        "Supabase", "Vercel", "Unity", "Godot", "Celeste", "Midjourney", "Suno", "API", "CLI", "UI", "UX",
    ]

    static let cutOffIssue = "Your answer was cut off. Write the complete prompt, shorter."

    func run(said: String, mode: Mode, context: AppContext, raw: Bool, recent: [RecentItem] = [],
             router: ModelRouter, onDelta: @escaping (String) -> Void) async -> Output {
        let cleaned = TextCleanup.clean(said)
        var out = Output(said: said, text: cleaned)
        if raw { return out }

        let clock = Stopwatch()
        do {
            out.request = try engine.buildRequest(EngineInput(transcript: said, mode: mode, context: context, recent: recent))
        } catch {
            return fallBack(out, note: "Engine error, pasted your words", log: "engine: \(error.localizedDescription)")
        }
        out.engineMs = clock.ms
        guard let req = out.request else { return out }
        out.route = req.route ?? "translate"
        // Nothing to translate and nothing to fix ("1, 2, 3", "yes", a lone name): paste it, no network at all.
        if req.route == "as_said" {
            out.text = req.asSaid.map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }.flatMap { $0.isEmpty ? nil : $0 } ?? cleaned
            return out
        }
        guard !router.chain.isEmpty else { return fallBack(out, note: "No API key, pasted your words", log: nil) }

        // 1. First answer, streamed into the pill.
        let messages: [LLMClient.Message] = [.init(role: "system", content: req.system), .init(role: "user", content: req.user)]
        let first: ModelRouter.Served
        switch await router.complete(messages: messages, maxTokens: req.maxTokens, onDelta: onDelta) {
        case .success(let s): first = s
        case .failure(let f):
            out.skipped = f.skipped
            return fallBack(out, note: f.offline ? "Offline, pasted your words" : "AI unavailable, pasted your words",
                            log: "llm: \(f.skipped.joined(separator: "; "))")
        }
        out.skipped = first.skipped
        out.firstTokenMs = first.firstTokenMs
        out.llmMs = first.totalMs
        out.servedBy = first.servedBy

        // 2. Guard. A cut-off answer is an issue too (and is never pasted).
        let guardContext = context.guardText
        func issues(_ s: ModelRouter.Served) -> [String] {
            (s.cutOff ? [Self.cutOffIssue] : []) + engine.check(said: said, output: s.text, request: req, context: guardContext)
        }
        out.guardFirst = issues(first)
        var pick = first
        out.guardFinal = out.guardFirst

        // 3. One retry with the issues as a correction turn, on the provider that answered. Silent in the pill.
        if !out.guardFirst.isEmpty {
            out.retried = true
            let fix = messages + [.init(role: "assistant", content: first.text),
                                  .init(role: "user", content: "Revise that text: \(out.guardFirst.joined(separator: " ")) Output only the revised text.")]
            let retryRouter = ModelRouter(chain: [first.endpoint] + router.chain.filter { $0 != first.endpoint },
                                          budget: router.budget, firstTokenTimeout: router.firstTokenTimeout)
            if case .success(let second) = await retryRouter.complete(messages: fix, maxTokens: req.maxTokens, onDelta: { _ in }) {
                out.retryMs = second.totalMs
                let secondIssues = issues(second)
                if Self.preferSecond(firstIssues: out.guardFirst, firstCut: first.cutOff,
                                     secondIssues: secondIssues, secondCut: second.cutOff) {
                    pick = second
                    out.guardFinal = secondIssues
                    if second.endpoint != first.endpoint { out.servedBy = second.servedBy }
                }
            } else {
                Log.info("guard retry failed, keeping the first answer")
            }
            Log.info("guard: \(out.guardFirst.joined(separator: " ")) -> retried, \(out.guardFinal.isEmpty ? "fixed" : "still: \(out.guardFinal.joined(separator: " "))")")
        }
        // Both answers cut off: neither is whole, paste the user's own words.
        if pick.cutOff { return fallBack(out, note: "AI answer cut off, pasted your words", log: "llm: cut off twice") }

        // The meaning still changed after the retry (a question became an order, a "not" got lost): a request falls
        // back to one clean call; talk already was the clean call, so it pastes the local cleanup of the user's words.
        if out.guardFinal.contains(where: { $0.hasPrefix(Self.noAskIssue) }) {
            if out.route == "translate" {
                return await cleanFallback(out, said: said, context: context, recent: recent, router: router)
            }
            out.text = cleaned
            out.terms = []
            Log.info("guard: meaning still changed on clean, pasted the local cleanup")
            return out
        }
        out.text = engine.tidy(pick.text, request: req)
        out.terms = engine.termsAdded(said: said, output: pick.text, domains: req.domains)
        return out
    }

    /// One literal call; if it fails or is cut off, the local cleanup. Either way the route is "clean", no terms.
    private func cleanFallback(_ o: Output, said: String, context: AppContext, recent: [RecentItem], router: ModelRouter) async -> Output {
        var o = o
        o.route = "clean"
        o.terms = []
        o.text = TextCleanup.clean(said)
        Log.info("guard: still added a request, falling back to clean")
        guard let lit = try? engine.buildRequest(EngineInput(transcript: said, mode: .literal, context: context, recent: recent, gate: false)) else { return o }
        let msgs: [LLMClient.Message] = [.init(role: "system", content: lit.system), .init(role: "user", content: lit.user)]
        if case .success(let s) = await router.complete(messages: msgs, maxTokens: lit.maxTokens, onDelta: { _ in }), !s.cutOff,
           !s.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            o.text = engine.tidy(s.text, request: lit)
            o.retryMs += s.totalMs
        }
        return o
    }

    /// The retry wins when it passes, or when it is whole and has no more issues than the first (it saw the fixes).
    static func preferSecond(firstIssues: [String], firstCut: Bool, secondIssues: [String], secondCut: Bool) -> Bool {
        if secondCut { return false }
        if firstCut || secondIssues.isEmpty { return true }
        return secondIssues.count <= firstIssues.count
    }

    private func fallBack(_ o: Output, note: String, log: String?) -> Output {
        var o = o
        o.fellBack = true
        o.note = note
        o.terms = []
        if let log { Log.error(log) }
        return o
    }
}

/// Short-term memory for the engine: the last up to 3 results from the same app within 10 minutes, newest first.
enum RecentMemory {
    static let maxAge: TimeInterval = 600
    static func items(from history: [HistoryEntry], app: AppContext, now: Date = Date()) -> [RecentItem] {
        let bundle = app.bundleID, name = app.appName
        guard bundle != nil || name != nil else { return [] }
        return history
            .filter { e in
                let age = now.timeIntervalSince(e.date)
                let sameApp = e.bundleID != nil && bundle != nil ? e.bundleID == bundle : (e.app != nil && e.app == name)
                return sameApp && age >= 0 && age <= maxAge && e.mode != "raw" && !e.said.isEmpty
            }
            .sorted { $0.date > $1.date }
            .prefix(3)
            .map { RecentItem(said: $0.said, output: $0.output, domains: $0.domains, kind: $0.kind,
                              ageS: max(0, now.timeIntervalSince($0.date)).rounded()) }
    }
}
