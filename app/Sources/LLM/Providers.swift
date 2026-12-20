import Foundation

/// The OpenAI-compatible providers the app knows. Order of `allCases` = failover order after the selected one.
enum ProviderID: String, CaseIterable, Codable, Identifiable {
    case cerebras, groq, openrouter, openai, custom, ollama, lmstudio
    var id: String { rawValue }

    var name: String {
        switch self {
        case .cerebras: "Cerebras"
        case .groq: "Groq"
        case .openrouter: "OpenRouter"
        case .openai: "OpenAI"
        case .ollama: "Ollama"
        case .lmstudio: "LM Studio"
        case .custom: "Custom"
        }
    }

    /// Short line under the name in the picker (replaced by "key saved" once there is one).
    var blurb: String {
        switch self {
        case .cerebras: "fastest"
        case .groq: "fast, free"
        case .openrouter: "many models"
        case .openai: "gpt-5.4 mini"
        case .ollama, .lmstudio: "local"
        case .custom: "your server"
        }
    }

    /// Picker order: hosted, local, custom last. (`allCases` order is the failover order.)
    static let pickerOrder: [ProviderID] = [.cerebras, .groq, .openrouter, .openai, .ollama, .lmstudio, .custom]

    var defaultBaseURL: String {
        switch self {
        case .cerebras: "https://api.cerebras.ai/v1"
        case .groq: "https://api.groq.com/openai/v1"
        case .openrouter: "https://openrouter.ai/api/v1"
        case .openai: "https://api.openai.com/v1"
        case .ollama: "http://localhost:11434/v1"
        case .lmstudio: "http://localhost:1234/v1"
        case .custom: ""
        }
    }

    /// Empty = the user names the model (local servers, custom).
    var defaultModel: String {
        switch self {
        case .cerebras: "gpt-oss-120b"
        case .groq: "openai/gpt-oss-120b"
        case .openrouter: "openai/gpt-oss-120b"
        case .openai: "gpt-5.4-mini"
        case .ollama, .lmstudio, .custom: ""
        }
    }

    /// Model placeholder shown when the default is empty.
    var modelPlaceholder: String {
        switch self {
        case .ollama: "gpt-oss:20b"
        case .lmstudio: "openai/gpt-oss-20b"
        case .custom: "model id"
        default: defaultModel
        }
    }

    /// Local servers need no key; they count as available when they answer.
    var isLocal: Bool { self == .ollama || self == .lmstudio }

    /// Guess the provider from a stored base URL (migration from the single-URL settings).
    static func guess(baseURL: String) -> ProviderID {
        let host = URL(string: baseURL)?.host?.lowercased() ?? ""
        if host.contains("cerebras") { return .cerebras }
        if host.contains("groq") { return .groq }
        if host.contains("openrouter") { return .openrouter }
        if host == "api.openai.com" { return .openai }
        if let port = URL(string: baseURL)?.port, host == "localhost" || host == "127.0.0.1" {
            if port == 11434 { return .ollama }
            if port == 1234 { return .lmstudio }
        }
        return .custom
    }
}

/// Cerebras only: Speed = gpt-oss-120b (reasoning low, ~0.5 s), Quality = qwen-3.8-27b (~1.1 s, closest to the brief voice).
enum CerebrasTier: String, CaseIterable, Identifiable {
    case speed, quality
    var id: String { rawValue }
    var title: String { self == .speed ? "Speed" : "Quality" }
    var model: String { self == .speed ? "gpt-oss-120b" : "qwen-3.8-27b" }
    var blurb: String { self == .speed ? "gpt-oss-120b · about 0.5 s" : "qwen-3.8-27b · about 1.1 s" }
}

/// One concrete endpoint to call: provider + URL + model + key, plus the per-model request quirks.
struct Endpoint: Equatable {
    var provider: ProviderID
    var baseURL: String
    var model: String
    var apiKey: String?

    /// "Cerebras · gpt-oss-120b": what the pill / history can show as `servedBy`.
    var label: String { "\(provider.name) · \(model)" }

    /// gpt-oss and OpenAI's gpt-5 family take a reasoning effort; others (qwen, llama...) get none.
    var reasoningEffort: String? {
        let m = model.lowercased()
        if m.contains("gpt-oss") { return "low" }
        if provider == .openai, m.hasPrefix("gpt-5") || m.hasPrefix("o") { return "low" }
        return nil
    }
    /// OpenAI reasoning models reject a custom temperature.
    var sendsTemperature: Bool {
        !(provider == .openai && (model.hasPrefix("gpt-5") || model.hasPrefix("o")))
    }
    /// Models that reason without an effort switch need more tokens and more time to the first answer word.
    var thinksFreely: Bool { reasoningEffort == nil && model.lowercased().contains("qwen") }
    /// No first token by then -> try the next provider. Quality (qwen) reasons first, so it gets longer.
    var firstTokenTimeout: TimeInterval { thinksFreely ? 4.0 : (provider.isLocal ? 6.0 : 2.5) }
}

/// Providers that answered 429 with Retry-After are skipped until then, so the next request goes straight
/// to a provider that works (Cerebras free tier: ~5 quick calls, then ~55 s of 429s).
final class Cooldowns: @unchecked Sendable {
    static let shared = Cooldowns()
    private let lock = NSLock()
    private var until: [ProviderID: Date] = [:]

    func coolDown(_ p: ProviderID, seconds: Double) {
        lock.withLock { until[p] = Date().addingTimeInterval(min(max(seconds, 1), 120)) }
    }
    func isCooling(_ p: ProviderID, now: Date = Date()) -> Bool {
        lock.withLock { (until[p] ?? .distantPast) > now }
    }
    func reset() { lock.withLock { until = [:] } }
}
