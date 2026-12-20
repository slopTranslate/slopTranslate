import Foundation
import Combine

enum HotkeyChoice: String, CaseIterable, Identifiable {
    case fn, rightOption
    var id: String { rawValue }
    var title: String { self == .fn ? "Fn (Globe)" : "Right Option" }
}

/// User preferences, persisted in UserDefaults. The API key lives in the Keychain (see KeyStore).
final class Settings: ObservableObject {
    static let shared = Settings()
    private let d = UserDefaults.standard

    @Published var mode: Mode { didSet { d.set(mode.rawValue, forKey: "mode") } }
    @Published var hotkey: HotkeyChoice { didSet { d.set(hotkey.rawValue, forKey: "hotkey") } }
    @Published var baseURL: String { didSet { d.set(baseURL, forKey: "baseURL") } }
    @Published var model: String { didSet { d.set(model, forKey: "model") } }
    @Published var onboarded: Bool { didSet { d.set(onboarded, forKey: "onboarded") } }
    /// Off by default: the app never reads files, so macOS never asks for file access. Opt-in for richer project context.
    @Published var readProjectFiles: Bool { didSet { d.set(readProjectFiles, forKey: "readProjectFiles") } }

    static let defaultBaseURL = "https://api.cerebras.ai/v1"
    static let defaultModel = "gpt-oss-120b"

    private init() {
        mode = Mode(rawValue: d.string(forKey: "mode") ?? "") ?? .sharpen
        hotkey = HotkeyChoice(rawValue: d.string(forKey: "hotkey") ?? "") ?? .fn
        baseURL = d.string(forKey: "baseURL") ?? Self.defaultBaseURL
        model = d.string(forKey: "model") ?? Self.defaultModel
        onboarded = d.bool(forKey: "onboarded")
        readProjectFiles = d.bool(forKey: "readProjectFiles")
    }
}
