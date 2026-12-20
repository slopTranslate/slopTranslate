import Foundation

/// Calls the selected provider and quietly fails over to the next usable one on 429, 5xx, a connection error,
/// silence past the first-token deadline, or a stream that breaks mid-answer. A partial answer is never returned.
struct ModelRouter {
    struct Served {
        var text: String
        var endpoint: Endpoint
        var firstTokenMs: Int
        var totalMs: Int
        var cutOff: Bool
        /// One line per failed try, for the log ("Cerebras: HTTP 429").
        var skipped: [String]
        var servedBy: String { endpoint.label + (skipped.isEmpty ? "" : " (failover)") }
    }
    struct Failure: Error {
        var last: LLMError?
        var skipped: [String]
        var offline: Bool { skipped.contains { $0.contains("Offline") } }
    }

    let chain: [Endpoint]
    /// Don't start another provider after this long: by then the cleaned transcript is the better answer.
    var budget: TimeInterval = 6
    var firstTokenTimeout: TimeInterval?

    /// Selected provider first, then every other provider that has a key or runs locally with a model name.
    /// Providers cooling down after a 429 go to the back (still tried if nothing else works).
    static func chain(settings: Settings, cooldowns: Cooldowns = .shared) -> [Endpoint] {
        let order = [settings.provider] + (settings.failover ? ProviderID.allCases.filter { $0 != settings.provider } : [])
        let usable = order.map { settings.endpoint($0) }.filter(isUsable)
        let warm = usable.filter { !cooldowns.isCooling($0.provider) }
        return warm + usable.filter { cooldowns.isCooling($0.provider) }
    }

    static func isUsable(_ e: Endpoint) -> Bool {
        guard !e.baseURL.isEmpty, !e.model.isEmpty, URL(string: e.baseURL)?.host != nil else { return false }
        if e.provider.isLocal { return true }
        let host = URL(string: e.baseURL)?.host ?? ""
        let localHost = host == "localhost" || host == "127.0.0.1"
        return localHost || !(e.apiKey ?? "").isEmpty
    }

    /// Streams the first try's text through `onDelta`. If that try breaks after showing text, later tries are
    /// silent (the pill can't un-type), and only a complete answer is returned.
    func complete(messages: [LLMClient.Message], maxTokens: Int?, onDelta: @escaping (String) -> Void,
                  cooldowns: Cooldowns = .shared) async -> Result<Served, Failure> {
        let clock = Stopwatch()
        var skipped: [String] = []
        var last: LLMError?
        let showed = Flag()
        for (i, ep) in chain.enumerated() {
            if i > 0, Double(clock.ms) / 1000 > budget { skipped.append("\(ep.provider.name): skipped, over budget"); break }
            if Task.isCancelled { break }
            let silent = showed.isSet
            let forward: (String) -> Void = silent ? { _ in } : { d in showed.set(); onDelta(d) }
            let client = LLMClient(config: .init(endpoint: ep, firstTokenTimeout: firstTokenTimeout))
            do {
                let r = try await client.stream(messages: messages, maxTokens: maxTokens, onDelta: forward)
                return .success(Served(text: r.text, endpoint: ep, firstTokenMs: r.firstTokenMs, totalMs: r.totalMs,
                                       cutOff: r.cutOff, skipped: skipped))
            } catch {
                let e = (error as? LLMError) ?? .connection(error.localizedDescription)
                last = e
                skipped.append("\(ep.provider.name): \(e.localizedDescription)")
                if case .http(429, let ra, _) = e { cooldowns.coolDown(ep.provider, seconds: ra ?? 20) }
                if case .http(let s, _, _) = e, s >= 500 { cooldowns.coolDown(ep.provider, seconds: 10) }
                Log.info("model: \(ep.label) failed (\(e.localizedDescription))\(e.shouldFailOver ? ", trying next" : "")")
                if !e.shouldFailOver { break }
            }
        }
        return .failure(Failure(last: last, skipped: skipped))
    }
}
