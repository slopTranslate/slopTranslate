import Foundation

// swiftc -typecheck Sources/LLM/CompletionStream.swift Tests/CompletionStreamTests.swift
@main
enum CompletionStreamTests {
    static func main() throws {
        let token = #"data: {"choices":[{"delta":{"content":" Hallo "}}]}"#
        for end in ["data: [DONE]", #"data: {"choices":[{"finish_reason":"stop"}]}"#] {
            var stream = CompletionStream()
            let delta = try stream.consume(token)
            precondition(delta == " Hallo ")
            _ = try stream.consume(end)
            let text = try stream.result()
            precondition(text == "Hallo")
        }
        for failure in ["", "data: {", #"data: {"error":{}}"#, #"data: {"choices":[{"finish_reason":"length"}]}"#] {
            var stream = CompletionStream()
            _ = try stream.consume(token)
            do {
                _ = try stream.consume(failure)
                _ = try stream.result()
                fatalError("Accepted partial completion: \(failure)")
            } catch is DecodingError {} catch is URLError {}
        }
    }
}
