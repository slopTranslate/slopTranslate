#if SLOPCORE
import Foundation

/// Thin JSON bridge over slopcore's C ABI. Every returned string is released with `slop_free`.
struct RustEngine: PromptEngine {
    let name = "slopcore"

    func buildRequest(_ input: EngineInput) throws -> EngineRequest {
        let data = try call(slop_build_request, JSONEncoder().encode(input))
        if let err = try? JSONDecoder().decode([String: String].self, from: data), let msg = err["error"] {
            throw EngineError(message: msg)
        }
        return try JSONDecoder().decode(EngineRequest.self, from: data)
    }

    func termsAdded(said: String, output: String, domains: [String]) -> [String] {
        struct In: Encodable { let said: String; let output: String; let domains: [String] }
        struct Out: Decodable { let terms: [String] }
        guard let body = try? JSONEncoder().encode(In(said: said, output: output, domains: domains)),
              let data = try? call(slop_terms_added, body),
              let out = try? JSONDecoder().decode(Out.self, from: data) else { return [] }
        return out.terms
    }

    private func call(_ fn: (UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>?, _ json: Data) throws -> Data {
        let input = String(decoding: json, as: UTF8.self)
        guard let ptr = input.withCString({ fn($0) }) else { throw EngineError(message: "slopcore returned null") }
        defer { slop_free(ptr) }
        return Data(String(cString: ptr).utf8)
    }
}
#endif
