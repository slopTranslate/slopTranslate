import Foundation

/// Fake OpenAI-compatible server inside URLSession (no sockets, no key, no network).
/// Each request is answered by `StubServer.handler`, which sees the provider host and the JSON body.
final class StubServer: URLProtocol, @unchecked Sendable {
    struct Reply {
        var status = 200
        var headers: [String: String] = [:]
        /// SSE `data:` payloads, sent one by one.
        var chunks: [String] = []
        var delay: Double = 0
        var gap: Double = 0.01
        /// Break the connection after this many chunks (nil = finish normally).
        var dieAfter: Int? = nil
        /// Never answer (the client's watchdog must give up).
        var hang = false

        static func ok(_ words: [String], finish: String = "stop", done: Bool = true) -> Reply {
            var c = words.map { delta($0) }
            c.append(#"{"choices":[{"delta":{},"finish_reason":"\#(finish)"}]}"#)
            if done { c.append("[DONE]") }
            return Reply(chunks: c)
        }
        static func delta(_ s: String) -> String {
            let esc = String(data: try! JSONSerialization.data(withJSONObject: [s], options: .fragmentsAllowed), encoding: .utf8)!
            return #"{"choices":[{"delta":{"content":\#(esc.dropFirst().dropLast())}}]}"#
        }
    }
    struct Seen { var host: String; var body: [String: Any] }

    nonisolated(unsafe) static var handler: (Seen) -> Reply = { _ in Reply(status: 500) }
    nonisolated(unsafe) static var seen: [Seen] = []
    private static let lock = NSLock()
    private var stopped = Flag()

    static func install() {
        let c = URLSessionConfiguration.ephemeral
        c.protocolClasses = [StubServer.self]
        LLMClient.session = LLMClient.makeSession(c)
    }
    static func reset(_ h: @escaping (Seen) -> Reply) { lock.withLock { seen = []; handler = h } }
    static var hosts: [String] { lock.withLock { seen.map(\.host) } }

    override class func canInit(with request: URLRequest) -> Bool { true }
    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

    override func startLoading() {
        let body = Self.readBody(request)
        let s = Seen(host: request.url?.host ?? "", body: body)
        let reply = Self.lock.withLock { () -> Reply in Self.seen.append(s); return Self.handler(s) }
        let url = request.url!, client = client, stopped = stopped
        DispatchQueue.global().async { [self] in
            if reply.hang { return }
            if reply.delay > 0 { Thread.sleep(forTimeInterval: reply.delay) }
            if stopped.isSet { return }
            let resp = HTTPURLResponse(url: url, statusCode: reply.status, httpVersion: "HTTP/1.1",
                                       headerFields: reply.headers.merging(["Content-Type": "text/event-stream"]) { a, _ in a })!
            client?.urlProtocol(self, didReceive: resp, cacheStoragePolicy: .notAllowed)
            if reply.status != 200 {
                client?.urlProtocol(self, didLoad: Data(#"{"error":"stub \#(reply.status)"}"#.utf8))
                client?.urlProtocolDidFinishLoading(self)
                return
            }
            for (i, c) in reply.chunks.enumerated() {
                if stopped.isSet { return }
                if let n = reply.dieAfter, i >= n {
                    client?.urlProtocol(self, didFailWithError: URLError(.networkConnectionLost))
                    return
                }
                client?.urlProtocol(self, didLoad: Data("data: \(c)\n\n".utf8))
                Thread.sleep(forTimeInterval: reply.gap)
            }
            if let n = reply.dieAfter, n >= reply.chunks.count {
                client?.urlProtocol(self, didFailWithError: URLError(.networkConnectionLost))
                return
            }
            client?.urlProtocolDidFinishLoading(self)
        }
    }

    override func stopLoading() { stopped.set() }

    private static func readBody(_ r: URLRequest) -> [String: Any] {
        var data = r.httpBody ?? Data()
        if data.isEmpty, let stream = r.httpBodyStream {
            stream.open()
            var buf = [UInt8](repeating: 0, count: 4096)
            while stream.hasBytesAvailable {
                let n = stream.read(&buf, maxLength: buf.count)
                if n <= 0 { break }
                data.append(buf, count: n)
            }
            stream.close()
        }
        return (try? JSONSerialization.jsonObject(with: data) as? [String: Any]) ?? [:]
    }
}
