import Foundation
import Combine

enum HotkeyChoice: String, CaseIterable, Identifiable {
    case fn, rightOption
    var id: String { rawValue }
    var title: String { self == .fn ? "Fn (Globe)" : "Right Option" }
}

/// User preferences, persisted in UserDefaults. API keys live in files (see KeyStore), never here.
final class Settings: ObservableObject {
    static let shared = Settings()
    private let d = UserDefaults.standard

    @Published var mode: Mode { didSet { d.set(mode.rawValue, forKey: "mode") } }
    @Published var hotkey: HotkeyChoice { didSet { d.set(hotkey.rawValue, forKey: "hotkey") } }
    /// The provider picked in Settings -> Model. Others are failover, used only when they have a key (or run locally).
    @Published var provider: ProviderID { didSet { d.set(provider.rawValue, forKey: "provider") } }
    /// Cerebras only: Speed (gpt-oss-120b) or Quality (qwen-3.8-27b).
    @Published var cerebrasTier: CerebrasTier { didSet { d.set(cerebrasTier.rawValue, forKey: "cerebrasTier") } }
    /// Per-provider overrides ("" = provider default). Keys: "baseURL.<id>", "model.<id>".
    @Published private var urls: [String: String] { didSet { d.set(urls, forKey: "providerURLs") } }
    @Published private var models: [String: String] { didSet { d.set(models, forKey: "providerModels") } }
    /// Try the other providers on 429 / 5xx / no answer. On by default.
    @Published var failover: Bool { didSet { d.set(failover, forKey: "failover") } }
    @Published var onboarded: Bool { didSet { d.set(onboarded, forKey: "onboarded") } }
    /// Off by default: the app never reads files, so macOS never asks for file access. Opt-in for richer project context.
    @Published var readProjectFiles: Bool { didSet { d.set(readProjectFiles, forKey: "readProjectFiles") } }
    /// On by default: after a paste, a fixed word ("taxes" -> "texts") goes into the personal dictionary.
    @Published var learnFixes: Bool { didSet { d.set(learnFixes, forKey: "learnFixes") } }

    static let defaultBaseURL = ProviderID.cerebras.defaultBaseURL
    static let defaultModel = ProviderID.cerebras.defaultModel

    func baseURL(_ p: ProviderID) -> String {
        let v = urls[p.rawValue] ?? ""
        return v.isEmpty ? p.defaultBaseURL : v
    }
    func setBaseURL(_ v: String, for p: ProviderID) {
        let t = v.trimmingCharacters(in: .whitespacesAndNewlines)
        urls[p.rawValue] = t == p.defaultBaseURL ? nil : t
    }
    func model(_ p: ProviderID) -> String {
        if p == .cerebras { return models[p.rawValue].flatMap { $0.isEmpty ? nil : $0 } ?? cerebrasTier.model }
        let v = models[p.rawValue] ?? ""
        return v.isEmpty ? p.defaultModel : v
    }
    func setModel(_ v: String, for p: ProviderID) {
        let t = v.trimmingCharacters(in: .whitespacesAndNewlines)
        let builtIn = p == .cerebras ? CerebrasTier.allCases.map(\.model) : [p.defaultModel]
        models[p.rawValue] = (t.isEmpty || builtIn.contains(t)) ? nil : t
        if p == .cerebras, let tier = CerebrasTier.allCases.first(where: { $0.model == t }) { cerebrasTier = tier }
    }
    /// True when the user typed their own model id for this provider.
    func hasCustomModel(_ p: ProviderID) -> Bool { !(models[p.rawValue] ?? "").isEmpty }

    /// The selected provider's URL and model (what onboarding, the menu bar and the CLI-style test use).
    var baseURL: String {
        get { baseURL(provider) }
        set { setBaseURL(newValue, for: provider) }
    }
    var model: String {
        get { model(provider) }
        set { setModel(newValue, for: provider) }
    }

    func endpoint(_ p: ProviderID) -> Endpoint {
        Endpoint(provider: p, baseURL: baseURL(p), model: model(p), apiKey: KeyStore.load(p))
    }

    private init() {
        mode = Mode(rawValue: d.string(forKey: "mode") ?? "") ?? .sharpen
        hotkey = HotkeyChoice(rawValue: d.string(forKey: "hotkey") ?? "") ?? .fn
        cerebrasTier = CerebrasTier(rawValue: d.string(forKey: "cerebrasTier") ?? "") ?? .speed
        urls = d.dictionary(forKey: "providerURLs") as? [String: String] ?? [:]
        models = d.dictionary(forKey: "providerModels") as? [String: String] ?? [:]
        failover = d.object(forKey: "failover") as? Bool ?? true
        onboarded = d.bool(forKey: "onboarded")
        readProjectFiles = d.bool(forKey: "readProjectFiles")
        learnFixes = d.object(forKey: "learnFixes") as? Bool ?? true
        if let p = ProviderID(rawValue: d.string(forKey: "provider") ?? "") {
            provider = p
        } else {
            // Migrate the single base URL + model from before providers existed.
            let oldURL = d.string(forKey: "baseURL") ?? Self.defaultBaseURL
            let oldModel = d.string(forKey: "model") ?? Self.defaultModel
            let p = ProviderID.guess(baseURL: oldURL)
            provider = p
            if oldURL != p.defaultBaseURL { urls[p.rawValue] = oldURL }
            setModel(oldModel, for: p)
        }
    }
}
