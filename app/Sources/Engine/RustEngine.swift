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

    func check(said: String, output: String, request: EngineRequest, context: String) -> [String] {
        struct In: Encodable { let said, output: String; let kind, mode: String?; let precision: Bool?; let context: String; let target: String?; let asks: Bool?; let plus: String? }
        struct Out: Decodable { let ok: Bool?; let issues: [String]?; let error: String? }
        let input = In(said: said, output: output, kind: request.kind, mode: request.mode, precision: request.precision, context: context, target: request.target, asks: request.asks, plus: request.plus)
        guard let body = try? JSONEncoder().encode(input), let data = try? call(slop_check, body),
              let out = try? JSONDecoder().decode(Out.self, from: data) else { return [] }
        if let e = out.error { Log.error("guard: \(e)"); return [] }  // a broken guard never blocks a paste
        return out.ok == true ? [] : (out.issues ?? [])
    }

    func tidy(_ text: String, request: EngineRequest) -> String {
        struct In: Encodable { let text: String; let target: String?; let plus: String? }
        struct Out: Decodable { let text: String? }
        guard let body = try? JSONEncoder().encode(In(text: text, target: request.target, plus: request.plus)),
              let data = try? call(slop_tidy, body),
              let out = try? JSONDecoder().decode(Out.self, from: data),
              let t = out.text, !t.isEmpty else { return text }  // a broken tidy never blocks a paste
        return t
    }

    var canLearn: Bool { true }

    func learn(pasted: String, now: String) -> [DictionaryTerm] {
        struct In: Encodable { let pasted, now: String }
        struct Out: Decodable { let fixes: [DictionaryTerm]? }
        guard let body = try? JSONEncoder().encode(In(pasted: pasted, now: now)),
              let data = try? call(slop_learn, body),
              let out = try? JSONDecoder().decode(Out.self, from: data) else { return [] }
        return out.fixes ?? []
    }

    private func call(_ fn: (UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>?, _ json: Data) throws -> Data {
        let input = String(decoding: json, as: UTF8.self)
        guard let ptr = input.withCString({ fn($0) }) else { throw EngineError(message: "slopcore returned null") }
        defer { slop_free(ptr) }
        return Data(String(cString: ptr).utf8)
    }
}
#endif
