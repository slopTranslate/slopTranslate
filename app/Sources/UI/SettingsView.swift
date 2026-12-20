import SwiftUI
import ServiceManagement

/// Settings, the Ink way: grouped hairline panels, keycaps for the hotkey, a custom mode switch, the model as one
/// row ("Cerebras · gpt-oss-120b · Connected" + Edit). SF Mono only for literal values (base URL, model id, path).
struct SettingsView: View {
    @ObservedObject private var settings = Settings.shared
    @State private var key = ""
    @State private var testResult = ""
    @State private var testing = false
    @State private var globeOK = GlobeKeySetting.isDoNothing
    @State private var launchAtLogin = SMAppService.mainApp.status == .enabled
    @State private var editingModel = false
    @State private var hasKey = KeyStore.load() != nil
    var previewEditing = false

    /// The provider as a name: "Cerebras" for api.cerebras.ai, otherwise the host.
    private var provider: String {
        let host = URL(string: settings.baseURL)?.host ?? settings.baseURL
        for (needle, name) in [("cerebras", "Cerebras"), ("openai", "OpenAI"), ("groq", "Groq"), ("openrouter", "OpenRouter"),
                               ("together", "Together"), ("fireworks", "Fireworks"), ("localhost", "Local"), ("127.0.0.1", "Local")]
        where host.contains(needle) { return name }
        return host
    }

    /// "Connected" once a test (or onboarding's key check) passed for this exact base URL + model.
    private var status: String {
        guard hasKey else { return "No API key" }
        return UserDefaults.standard.string(forKey: "ui.verifiedModel") == "\(settings.baseURL)|\(settings.model)"
            ? "Connected" : "Key saved"
    }

    private var modelRow: some View {
        HStack(spacing: 0) {
            Text(provider).foregroundStyle(Ink.ink)
            Text("  ·  ").foregroundStyle(Ink.tertiary)
            Text(settings.model).font(Ink.mono(12)).foregroundStyle(Ink.secondary)
            Text("  ·  ").foregroundStyle(Ink.tertiary)
            Circle().fill(status == "No API key" ? Color.clear : Ink.ink)
                .overlay(Circle().strokeBorder(Ink.secondary, lineWidth: status == "No API key" ? 1 : 0))
                .frame(width: 6, height: 6).padding(.trailing, 6)
            Text(status).foregroundStyle(Ink.secondary)
            Spacer(minLength: 8)
            Button(editingModel ? "Done" : "Edit") { withAnimation(Ink.quick) { editingModel.toggle() } }
                .buttonStyle(InkButtonStyle(prominent: false, compact: true))
        }
        .font(Ink.text(13))
        .lineLimit(1)
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                Text("Settings").inkHeading(24).padding(.bottom, 16)

                section("Hold to talk") {
                    HStack(spacing: 8) {
                        ForEach(HotkeyChoice.allCases) { choice in hotkeyTile(choice) }
                    }
                    HStack(spacing: 6) {
                        Text("Let go to paste.").foregroundStyle(Ink.secondary)
                        Text("Add").foregroundStyle(Ink.tertiary)
                        Keycap(label: "ctrl", size: 10)
                        Text("for raw words,").foregroundStyle(Ink.tertiary)
                        Keycap(label: "esc", size: 10)
                        Text("cancels.").foregroundStyle(Ink.tertiary)
                    }
                    .font(Ink.text(13))
                    if settings.hotkey == .fn && !globeOK {
                        HStack(spacing: 12) {
                            Text("The Globe key also opens emoji or switches input.")
                                .font(Ink.text(13)).foregroundStyle(Ink.secondary)
                            Spacer(minLength: 8)
                            Button("Turn off Globe shortcut") { GlobeKeySetting.setDoNothing(); globeOK = GlobeKeySetting.isDoNothing }
                                .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                        }
                    }
                }

                section("Mode") {
                    ModeSwitch(mode: $settings.mode)
                }

                section("Model") {
                    modelRow
                    if editingModel {
                        VStack(alignment: .leading, spacing: 10) {
                            labeled("API key") {
                                HStack(spacing: 8) {
                                    InkField(placeholder: "Paste a key to replace it", text: $key, secure: true, onSubmit: saveKey)
                                    Button("Save", action: saveKey)
                                        .buttonStyle(InkButtonStyle(prominent: !key.isEmpty, compact: true))
                                        .disabled(key.isEmpty)
                                }
                            }
                            labeled("Base URL") { InkField(placeholder: Settings.defaultBaseURL, text: $settings.baseURL) }
                            labeled("Model") { InkField(placeholder: Settings.defaultModel, text: $settings.model) }
                            HStack(spacing: 12) {
                                Color.clear.frame(width: 64, height: 1)
                                Button(testing ? "Testing…" : "Test connection", action: test)
                                    .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                                    .disabled(testing)
                                Text(testResult).font(Ink.text(13)).foregroundStyle(Ink.secondary).lineLimit(2)
                                Spacer(minLength: 0)
                                if settings.baseURL != Settings.defaultBaseURL || settings.model != Settings.defaultModel {
                                    Button("Reset to Cerebras") {
                                        settings.baseURL = Settings.defaultBaseURL
                                        settings.model = Settings.defaultModel
                                    }
                                    .buttonStyle(.plain).font(Ink.text(13)).foregroundStyle(Ink.secondary)
                                }
                            }
                            (Text("Key stored in ") + Text("~/.config/sloptranslate/key").font(Ink.mono(12)))
                                .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                                .padding(.leading, 76)
                        }
                        .transition(.opacity.combined(with: .move(edge: .top)))
                    }
                }

                section("General", last: true) {
                    HStack {
                        Text("Launch at login").font(Ink.text(13)).foregroundStyle(Ink.ink)
                        Spacer()
                        InkSwitch(isOn: $launchAtLogin)
                    }
                    HStack(alignment: .top) {
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Read project files").font(Ink.text(13)).foregroundStyle(Ink.ink)
                            Text("Looks at a project's settings files for better context. macOS will ask for file access. Off by default.")
                                .font(Ink.text(12)).foregroundStyle(Ink.secondary).fixedSize(horizontal: false, vertical: true)
                        }
                        Spacer(minLength: 16)
                        InkSwitch(isOn: $settings.readProjectFiles)
                    }
                }
            }
            .padding(.horizontal, 32)
            .padding(.top, 40)
            .padding(.bottom, 32)
        }
        .scrollIndicators(.never)
        .frame(width: 520, height: 640)
        .background(Ink.surface)
        .onChange(of: launchAtLogin) { _, on in
            do { on ? try SMAppService.mainApp.register() : try SMAppService.mainApp.unregister() }
            catch { launchAtLogin = !on }
        }
        .onAppear { if previewEditing { editingModel = true } }
    }

    // MARK: - Pieces

    private func section<C: View>(_ title: String, last: Bool = false, @ViewBuilder _ content: () -> C) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(title).font(Ink.text(13, .semibold)).foregroundStyle(Ink.ink)
            VStack(alignment: .leading, spacing: 12) { content() }
        }
        .padding(.vertical, 16)
        .overlay(alignment: .top) { Rectangle().fill(Ink.hairline).frame(height: 1) }
    }

    private func labeled<C: View>(_ label: String, @ViewBuilder _ content: () -> C) -> some View {
        HStack(alignment: .top, spacing: 12) {
            Text(label).font(Ink.text(13)).foregroundStyle(Ink.tertiary).frame(width: 64, height: 28, alignment: .leading)
            content()
        }
    }

    private func hotkeyTile(_ choice: HotkeyChoice) -> some View {
        let on = settings.hotkey == choice
        return Button { withAnimation(Ink.quick) { settings.hotkey = choice } } label: {
            HStack(spacing: 10) {
                Keycap(label: choice == .fn ? "fn" : "⌥", size: 12)
                VStack(alignment: .leading, spacing: 1) {
                    Text(choice == .fn ? "Fn" : "Right Option").font(Ink.text(13, .medium)).foregroundStyle(Ink.ink)
                    Text(choice == .fn ? "the Globe key" : "if Fn is taken").font(Ink.text(11)).foregroundStyle(Ink.tertiary)
                }
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 12)
            .frame(maxWidth: .infinity, minHeight: 52)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(on ? Ink.wash : .clear))
            .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(on ? Ink.ink.opacity(0.8) : Ink.hairline, lineWidth: 1))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    private func saveKey() {
        let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        if KeyStore.save(trimmed) { hasKey = true; testResult = "Key saved" } else { testResult = "Couldn't save the key" }
        key = ""
    }

    private func test() {
        guard let apiKey = KeyStore.load() else { testResult = "No key saved"; return }
        testing = true
        testResult = ""
        let client = LLMClient(config: .init(baseURL: settings.baseURL, model: settings.model, apiKey: apiKey))
        Task {
            do {
                let r = try await client.stream(system: "Reply with one word.", user: "Say ok.", maxTokens: 16) { _ in }
                testResult = "Connected · first token \(r.firstTokenMs) ms · total \(r.totalMs) ms"
                UserDefaults.standard.set("\(settings.baseURL)|\(settings.model)", forKey: "ui.verifiedModel")
            } catch { testResult = error.localizedDescription }
            testing = false
        }
    }
}

/// Unslop / Cracked / Tryhard as three columns with a sliding ink plate under the picked one.
struct ModeSwitch: View {
    @Binding var mode: Mode
    @Namespace private var plate

    static func line(_ m: Mode) -> String { m.blurb }

    var body: some View {
        HStack(spacing: 4) {
            ForEach(Mode.allCases) { m in
                let on = m == mode
                Button { withAnimation(Ink.quick) { mode = m } } label: {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(m.displayName).font(Ink.text(13, .medium))
                            .foregroundStyle(on ? Ink.inverse : Ink.ink)
                        Text(Self.line(m)).font(Ink.text(12))
                            .foregroundStyle(on ? Ink.inverse.opacity(0.64) : Ink.tertiary)
                            .lineLimit(2).fixedSize(horizontal: false, vertical: true)
                    }
                    .frame(maxWidth: .infinity, minHeight: 56, alignment: .topLeading)
                    .padding(10)
                    .background {
                        if on {
                            RoundedRectangle(cornerRadius: 8, style: .continuous).fill(Ink.ink)
                                .matchedGeometryEffect(id: "plate", in: plate)
                        }
                    }
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
            }
        }
        .padding(4)
        .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(Ink.wash))
        .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(Ink.hairline, lineWidth: 1))
    }
}
