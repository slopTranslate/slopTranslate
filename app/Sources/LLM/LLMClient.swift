import Foundation

/// OpenAI-compatible chat completions over SSE (default Cerebras gpt-oss-120b, reasoning low).
struct LLMClient {
    struct Config {
        var baseURL: String
        var model: String
        var apiKey: String
        /// No first content token by then -> give up (caller pastes the cleaned transcript).
        var firstTokenTimeout: TimeInterval = 3
        var totalTimeout: TimeInterval = 12
    }
    struct Result { var text: String; var firstTokenMs: Int; var totalMs: Int }

    let config: Config
    private static let session: URLSession = {
        let c = URLSessionConfiguration.ephemeral
        c.httpMaximumConnectionsPerHost = 2
        c.timeoutIntervalForRequest = 12
        return URLSession(configuration: c)
    }()

    /// Opens the TLS connection while the user is still talking so the real request skips the handshake.
    func prewarm() {
        guard var req = request(path: "models") else { return }
        req.httpMethod = "GET"
        Self.session.dataTask(with: req).resume()
    }

    func stream(system: String, user: String, maxTokens: Int?, onDelta: @escaping (String) -> Void) async throws -> Result {
        guard var req = request(path: "chat/completions") else { throw EngineError(message: "Bad base URL") }
        var body: [String: Any] = [
            "model": config.model, "stream": true, "temperature": 0.3,
            "messages": [["role": "system", "content": system], ["role": "user", "content": user]],
        ]
        if config.model.hasPrefix("gpt-oss") { body["reasoning_effort"] = "low" }
        if let maxTokens { body["max_completion_tokens"] = maxTokens + 400 }  // headroom for reasoning tokens
        req.httpMethod = "POST"
        req.httpBody = try JSONSerialization.data(withJSONObject: body)

        let clock = Stopwatch()
        let started = Flag()
        return try await withThrowingTaskGroup(of: Result?.self) { group in
            group.addTask {
                let (bytes, response) = try await Self.session.bytes(for: req)
                guard let http = response as? HTTPURLResponse else { throw EngineError(message: "No HTTP response") }
                guard http.statusCode == 200 else {
                    var detail = ""
                    for try await line in bytes.lines { detail += line; if detail.count > 300 { break } }
                    throw EngineError(message: "HTTP \(http.statusCode): \(detail.prefix(200))")
                }
                var text = "", first = -1
                for try await line in bytes.lines {
                    guard line.hasPrefix("data:") else { continue }
                    let payload = line.dropFirst(5).trimmingCharacters(in: .whitespaces)
                    if payload == "[DONE]" { break }
                    guard let delta = Self.delta(payload), !delta.isEmpty else { continue }
                    if first < 0 { first = clock.ms; started.set() }
                    text += delta
                    onDelta(delta)
                }
                return Result(text: text.trimmingCharacters(in: .whitespacesAndNewlines), firstTokenMs: first, totalMs: clock.ms)
            }
            group.addTask { [config] in
                try await Task.sleep(for: .seconds(config.firstTokenTimeout))
                if started.isSet { try await Task.sleep(for: .seconds(config.totalTimeout - config.firstTokenTimeout)) }
                return nil
            }
            // First finisher wins; the watchdog only matters if no content has started by its deadline.
            guard let first = try await group.next() else { throw EngineError(message: "LLM stream ended") }
            if let result = first { group.cancelAll(); return result }
            group.cancelAll()
            throw EngineError(message: "AI timed out")
        }
    }

    private func request(path: String) -> URLRequest? {
        let base = config.baseURL.hasSuffix("/") ? config.baseURL : config.baseURL + "/"
        guard let url = URL(string: path, relativeTo: URL(string: base)) else { return nil }
        var req = URLRequest(url: url)
        req.setValue("Bearer \(config.apiKey)", forHTTPHeaderField: "Authorization")
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        return req
    }

    private static func delta(_ json: String) -> String? {
        guard let obj = try? JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any],
              let choice = (obj["choices"] as? [[String: Any]])?.first,
              let delta = choice["delta"] as? [String: Any] else { return nil }
        return delta["content"] as? String
    }
}

/// Thread-safe one-way latch.
final class Flag: @unchecked Sendable {
    private let lock = NSLock()
    private var value = false
    var isSet: Bool { lock.withLock { value } }
    func set() { lock.withLock { value = true } }
}
