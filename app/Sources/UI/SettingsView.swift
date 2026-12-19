import SwiftUI
import ServiceManagement

struct SettingsView: View {
    @ObservedObject private var settings = Settings.shared
    @State private var key = ""
    @State private var keyStatus = ""
    @State private var testResult = ""
    @State private var testing = false
    @State private var globeOK = GlobeKeySetting.isDoNothing
    @State private var launchAtLogin = SMAppService.mainApp.status == .enabled

    var body: some View {
        Form {
            Section("Model") {
                SecureField("API key", text: $key, prompt: Text(keyStatus))
                    .onSubmit(saveKey)
                HStack {
                    Button("Save Key", action: saveKey).disabled(key.isEmpty)
                    Button(testing ? "Testing…" : "Test Connection", action: test).disabled(testing)
                    Text(testResult).font(.caption).foregroundStyle(.secondary).lineLimit(2)
                }
                TextField("Base URL", text: $settings.baseURL)
                TextField("Model", text: $settings.model)
                Button("Reset to Cerebras gpt-oss-120b") {
                    settings.baseURL = Settings.defaultBaseURL
                    settings.model = Settings.defaultModel
                }.buttonStyle(.link)
            }
            Section("Dictation") {
                Picker("Mode", selection: $settings.mode) {
                    ForEach(Mode.allCases) { Text($0.title).tag($0) }
                }.pickerStyle(.segmented)
                Picker("Hold to talk", selection: $settings.hotkey) {
                    ForEach(HotkeyChoice.allCases) { Text($0.title).tag($0) }
                }
                Text("Hold to talk, release to paste. Add Ctrl for raw dictation. Esc cancels.")
                    .font(.caption).foregroundStyle(.secondary)
                if settings.hotkey == .fn && !globeOK {
                    HStack {
                        Text("Globe key is set to open emoji or switch input.").font(.caption)
                        Button("Set to Do Nothing") { GlobeKeySetting.setDoNothing(); globeOK = GlobeKeySetting.isDoNothing }
                    }
                }
            }
            Section {
                Toggle("Launch at login", isOn: $launchAtLogin)
                    .onChange(of: launchAtLogin) { _, on in
                        do { on ? try SMAppService.mainApp.register() : try SMAppService.mainApp.unregister() }
                        catch { launchAtLogin = !on }
                    }
            }
        }
        .formStyle(.grouped)
        .onAppear { keyStatus = KeyStore.load() == nil ? "Paste your key" : "Saved (~/.config/sloptranslate/key)" }
    }

    private func saveKey() {
        let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        keyStatus = KeyStore.save(trimmed) ? "Saved to ~/.config/sloptranslate/key" : "Couldn't save"
        key = ""
    }

    private func test() {
        guard let apiKey = KeyStore.load() else { testResult = "No key saved"; return }
        testing = true
        let client = LLMClient(config: .init(baseURL: settings.baseURL, model: settings.model, apiKey: apiKey))
        Task {
            do {
                let r = try await client.stream(system: "Reply with one word.", user: "Say ok.", maxTokens: 16) { _ in }
                testResult = "OK, first token \(r.firstTokenMs) ms, total \(r.totalMs) ms"
            } catch { testResult = error.localizedDescription }
            testing = false
        }
    }
}
