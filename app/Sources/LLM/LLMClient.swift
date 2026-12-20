import Foundation

/// Why a call failed, sorted by what the caller should do about it.
enum LLMError: LocalizedError, Equatable {
    case badURL
    case http(status: Int, retryAfter: Double?, detail: String)
    case connection(String)
    /// Nothing came back (not even reasoning) before the first-token deadline.
    case noFirstToken
    /// The stream broke after some text: that text is partial and must never be pasted.
    case cutOff(partialChars: Int)
    case totalTimeout
    case empty(String)

    /// Worth trying the next provider: rate limit, server trouble, network, silence, a broken stream.
    var shouldFailOver: Bool {
        switch self {
        case .http(let s, _, _): s == 429 || s == 408 || s >= 500
        case .connection, .noFirstToken, .cutOff, .totalTimeout, .empty: true
        case .badURL: false
        }
    }

    var errorDescription: String? {
        switch self {
        case .badURL: "Bad base URL"
        case .http(let s, _, let d): "HTTP \(s)\(d.isEmpty ? "" : ": \(d)")"
        case .connection(let m): m
        case .noFirstToken: "No answer in time"
        case .cutOff(let n): "Answer cut off after \(n) chars"
        case .totalTimeout: "AI timed out"
        case .empty(let m): m
        }
    }
}

/// OpenAI-compatible chat completions over SSE. One client = one endpoint; failover lives in `ModelRouter`.
struct LLMClient {
    struct Config {
        var endpoint: Endpoint
        /// No delta at all (content or reasoning) by then -> `.noFirstToken`.
        var firstTokenTimeout: TimeInterval
        var totalTimeout: TimeInterval = 12

        init(endpoint: Endpoint, firstTokenTimeout: TimeInterval? = nil, totalTimeout: TimeInterval = 12) {
            self.endpoint = endpoint
            self.firstTokenTimeout = firstTokenTimeout ?? endpoint.firstTokenTimeout
            self.totalTimeout = totalTimeout
        }
        /// Old call sites (onboarding, settings test): a bare URL + model + key, provider guessed from the URL.
        init(baseURL: String, model: String, apiKey: String) {
            self.init(endpoint: Endpoint(provider: .guess(baseURL: baseURL), baseURL: baseURL, model: model, apiKey: apiKey))
        }
    }
    struct Message: Codable, Equatable { var role: String; var content: String }
    struct Result { var text: String; var firstTokenMs: Int; var totalMs: Int; var cutOff: Bool }

    let config: Config

    /// Shared so the TLS connection opened by `prewarm` is reused. Tests swap in a stubbed configuration.
    nonisolated(unsafe) static var session: URLSession = makeSession(URLSessionConfiguration.ephemeral)
    static func makeSession(_ c: URLSessionConfiguration) -> URLSession {
        c.httpMaximumConnectionsPerHost = 2
        c.timeoutIntervalForRequest = 12
        c.waitsForConnectivity = false
        return URLSession(configuration: c)
    }

    /// Opens the TLS connection while the user is still talking so the real request skips the handshake.
    func prewarm() {
        guard var req = request(path: "models") else { return }
        req.httpMethod = "GET"
        req.timeoutInterval = 5
        Self.session.dataTask(with: req).resume()
    }

    /// GET /models: ids the server offers (used to fill in a local model name and to probe reachability).
    func listModels(timeout: TimeInterval = 1.5) async -> [String]? {
        guard var req = request(path: "models") else { return nil }
        req.httpMethod = "GET"
        req.timeoutInterval = timeout
        guard let (data, resp) = try? await Self.session.data(for: req),
              (resp as? HTTPURLResponse)?.statusCode == 200,
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let list = obj["data"] as? [[String: Any]] else { return nil }
        return list.compactMap { $0["id"] as? String }
    }

    func stream(system: String, user: String, maxTokens: Int?, onDelta: @escaping (String) -> Void) async throws -> Result {
        try await stream(messages: [.init(role: "system", content: system), .init(role: "user", content: user)],
                         maxTokens: maxTokens, onDelta: onDelta)
    }

    func body(messages: [Message], maxTokens: Int?) -> [String: Any] {
        let ep = config.endpoint
        var body: [String: Any] = [
            "model": ep.model, "stream": true,
            "messages": messages.map { ["role": $0.role, "content": $0.content] },
        ]
        if ep.sendsTemperature { body["temperature"] = 0.3 }
        if let effort = ep.reasoningEffort {
            if ep.provider == .openrouter { body["reasoning"] = ["effort": effort] } else { body["reasoning_effort"] = effort }
        }
        if let maxTokens {
            // Headroom for reasoning tokens; models that think without an effort switch get double.
            body["max_completion_tokens"] = ep.thinksFreely ? maxTokens * 2 : maxTokens + 400
        }
        return body
    }

    func stream(messages: [Message], maxTokens: Int?, onDelta: @escaping (String) -> Void) async throws -> Result {
        guard var req = request(path: "chat/completions") else { throw LLMError.badURL }
        req.httpMethod = "POST"
        req.httpBody = try JSONSerialization.data(withJSONObject: body(messages: messages, maxTokens: maxTokens))
        req.timeoutInterval = config.totalTimeout

        let clock = Stopwatch()
        let alive = Flag()
        let partial = Counter()
        let config = config
        return try await withThrowingTaskGroup(of: Result?.self) { group in
            group.addTask {
                let bytes: URLSession.AsyncBytes, response: URLResponse
                do { (bytes, response) = try await Self.session.bytes(for: req) } catch {
                    throw Self.map(error, partial: 0)
                }
                guard let http = response as? HTTPURLResponse else { throw LLMError.connection("No HTTP response") }
                guard http.statusCode == 200 else {
                    var detail = ""
                    do { for try await line in bytes.lines { detail += line; if detail.count > 300 { break } } } catch {}
                    let ra = http.value(forHTTPHeaderField: "Retry-After").flatMap { Double($0.trimmingCharacters(in: .whitespaces)) }
                    throw LLMError.http(status: http.statusCode, retryAfter: ra, detail: Self.redact(String(detail.prefix(200))))
                }
                var text = "", first = -1, done = false, cut = false
                do {
                    for try await line in bytes.lines {
                        guard line.hasPrefix("data:") else { continue }
                        let payload = line.dropFirst(5).trimmingCharacters(in: .whitespaces)
                        if payload == "[DONE]" { done = true; break }
                        let chunk = Self.parse(payload)
                        if chunk.any { alive.set() }
                        if let reason = chunk.finish { done = true; if reason == "length" { cut = true } }
                        guard let delta = chunk.content, !delta.isEmpty else { continue }
                        if first < 0 { first = clock.ms }
                        text += delta
                        partial.set(text.count)
                        onDelta(delta)
                    }
                } catch {
                    throw Self.map(error, partial: text.count)
                }
                // A stream that just stops (no [DONE], no finish_reason) was cut by the network or the server.
                if !done { throw LLMError.cutOff(partialChars: text.count) }
                let clean = Self.stripThink(text).trimmingCharacters(in: .whitespacesAndNewlines)
                if clean.isEmpty { throw LLMError.empty(text.isEmpty ? "Empty answer" : "Only reasoning came back") }
                return Result(text: clean, firstTokenMs: first, totalMs: clock.ms, cutOff: cut)
            }
            group.addTask {
                try await Task.sleep(for: .seconds(config.firstTokenTimeout))
                if alive.isSet { try await Task.sleep(for: .seconds(max(0, config.totalTimeout - config.firstTokenTimeout))) }
                return nil
            }
            // First finisher wins; the watchdog only matters if nothing has started by its deadline.
            defer { group.cancelAll() }
            guard let first = try await group.next() else { throw LLMError.connection("LLM stream ended") }
            if let result = first { return result }
            if partial.value > 0 { throw LLMError.cutOff(partialChars: partial.value) }
            throw alive.isSet ? LLMError.totalTimeout : LLMError.noFirstToken
        }
    }

    private func request(path: String) -> URLRequest? {
        let raw = config.endpoint.baseURL.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !raw.isEmpty else { return nil }
        let base = raw.hasSuffix("/") ? raw : raw + "/"
        guard let url = URL(string: path, relativeTo: URL(string: base)) else { return nil }
        var req = URLRequest(url: url)
        if let key = config.endpoint.apiKey, !key.isEmpty { req.setValue("Bearer \(key)", forHTTPHeaderField: "Authorization") }
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        if config.endpoint.provider == .openrouter {
            req.setValue("slopTranslate", forHTTPHeaderField: "X-Title")
        }
        return req
    }

    private static func map(_ error: Error, partial: Int) -> LLMError {
        if partial > 0 { return .cutOff(partialChars: partial) }
        if let e = error as? LLMError { return e }
        if let u = error as? URLError {
            if u.code == .timedOut { return .noFirstToken }
            return .connection(u.code == .notConnectedToInternet ? "Offline" : "Connection failed (\(u.code.rawValue))")
        }
        if error is CancellationError { return .connection("Cancelled") }
        return .connection(error.localizedDescription)
    }

    /// Error bodies can echo a header back; never let anything key-shaped reach the log.
    static func redact(_ s: String) -> String {
        s.replacingOccurrences(of: #"(sk|csk|gsk|or|key)[-_][A-Za-z0-9_\-]{8,}"#, with: "[redacted]", options: .regularExpression)
            .replacingOccurrences(of: #"Bearer\s+\S+"#, with: "Bearer [redacted]", options: .regularExpression)
    }

    struct Chunk { var content: String?; var finish: String?; var any = false }
    static func parse(_ json: String) -> Chunk {
        guard let obj = try? JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any],
              let choice = (obj["choices"] as? [[String: Any]])?.first else { return Chunk() }
        let delta = choice["delta"] as? [String: Any]
        let content = delta?["content"] as? String
        let reasoning = (delta?["reasoning"] as? String) ?? (delta?["reasoning_content"] as? String)
        let finish = choice["finish_reason"] as? String
        return Chunk(content: content, finish: finish,
                     any: !(content ?? "").isEmpty || !(reasoning ?? "").isEmpty || finish != nil)
    }

    /// Hide `<think>...</think>` blocks some local models put inside the content.
    static func stripThink(_ s: String) -> String {
        guard s.contains("<think>") else { return s }
        return s.replacingOccurrences(of: #"(?s)<think>.*?(</think>|$)"#, with: "", options: .regularExpression)
    }
}

/// Thread-safe one-way latch.
final class Flag: @unchecked Sendable {
    private let lock = NSLock()
    private var value = false
    var isSet: Bool { lock.withLock { value } }
    func set() { lock.withLock { value = true } }
}

/// Thread-safe last-value box.
final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var v = 0
    var value: Int { lock.withLock { v } }
    func set(_ n: Int) { lock.withLock { v = n } }
}
