import Foundation

struct CompletionStream {
    private struct Chunk: Decodable {
        struct Choice: Decodable {
            struct Delta: Decodable { let content: String? }
            let delta: Delta?
            let finish_reason: String?
        }
        let choices: [Choice]
    }

    private let decoder = JSONDecoder()
    private var text = ""
    private(set) var finished = false

    mutating func consume(_ line: String) throws -> String? {
        guard line.hasPrefix("data:") else { return nil }
        let payload = line.dropFirst(5).trimmingCharacters(in: .whitespaces)
        if payload == "[DONE]" { finished = true; return nil }
        let chunk = try decoder.decode(Chunk.self, from: Data(payload.utf8))
        guard let choice = chunk.choices.first else { return nil }
        if let reason = choice.finish_reason {
            guard reason == "stop" else { throw URLError(.badServerResponse) }
            finished = true
        }
        guard let delta = choice.delta?.content, !delta.isEmpty else { return nil }
        text += delta
        return delta
    }

    func result() throws -> String {
        guard finished else { throw URLError(.networkConnectionLost) }
        return text.trimmingCharacters(in: .whitespacesAndNewlines)
    }
}
