import SwiftUI
import ServiceManagement

/// Settings, the Ink way: grouped hairline panels, keycaps for the hotkey, a custom mode switch, mono for values.
struct SettingsView: View {
    @ObservedObject private var settings = Settings.shared
    @State private var key = ""
    @State private var keyStatus = ""
    @State private var testResult = ""
    @State private var testing = false
    @State private var globeOK = GlobeKeySetting.isDoNothing
    @State private var launchAtLogin = SMAppService.mainApp.status == .enabled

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
                    .font(Ink.text(12))
                    if settings.hotkey == .fn && !globeOK {
                        HStack(spacing: 12) {
                            Text("The Globe key also opens emoji or switches input.")
                                .font(Ink.text(12)).foregroundStyle(Ink.secondary)
                            Spacer(minLength: 8)
                            Button("Set to Do Nothing") { GlobeKeySetting.setDoNothing(); globeOK = GlobeKeySetting.isDoNothing }
                                .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                        }
                    }
                }

                section("Mode") {
                    ModeSwitch(mode: $settings.mode)
                }

                section("Model") {
                    labeled("api key") {
                        VStack(alignment: .leading, spacing: 6) {
                            HStack(spacing: 8) {
                                InkField(placeholder: "paste a key to replace it", text: $key, secure: true, onSubmit: saveKey)
                                Button("Save", action: saveKey)
                                    .buttonStyle(InkButtonStyle(prominent: !key.isEmpty, compact: true))
                                    .disabled(key.isEmpty)
                            }
                            Text(keyStatus).font(Ink.mono(11)).foregroundStyle(Ink.tertiary)
                        }
                    }
                    labeled("base url") { InkField(placeholder: Settings.defaultBaseURL, text: $settings.baseURL) }
                    labeled("model") { InkField(placeholder: Settings.defaultModel, text: $settings.model) }
                    HStack(spacing: 12) {
                        Button(testing ? "Testing…" : "Test connection", action: test)
                            .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                            .disabled(testing)
                        Text(testResult).font(Ink.mono(11)).foregroundStyle(Ink.secondary).lineLimit(2)
                        Spacer(minLength: 0)
                        if settings.baseURL != Settings.defaultBaseURL || settings.model != Settings.defaultModel {
                            Button("Reset to Cerebras") {
                                settings.baseURL = Settings.defaultBaseURL
                                settings.model = Settings.defaultModel
                            }
                            .buttonStyle(.plain).font(Ink.text(12)).foregroundStyle(Ink.secondary)
                        }
                    }
                }

                section("General", last: true) {
                    HStack {
                        Text("Launch at login").font(Ink.text(13)).foregroundStyle(Ink.ink)
                        Spacer()
                        InkSwitch(isOn: $launchAtLogin)
                    }
                }
            }
            .padding(.horizontal, 32)
            .padding(.top, 40)
            .padding(.bottom, 32)
        }
        .scrollIndicators(.never)
        .frame(width: 520, height: 760)
        .background(Ink.surface)
        .onChange(of: launchAtLogin) { _, on in
            do { on ? try SMAppService.mainApp.register() : try SMAppService.mainApp.unregister() }
            catch { launchAtLogin = !on }
        }
        .onAppear { keyStatus = KeyStore.load() == nil ? "no key yet · stored in ~/.config/sloptranslate/key" : "saved · ~/.config/sloptranslate/key" }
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
            Text(label).font(Ink.mono(11)).foregroundStyle(Ink.tertiary).frame(width: 64, height: 32, alignment: .leading)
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
        keyStatus = KeyStore.save(trimmed) ? "saved · ~/.config/sloptranslate/key" : "couldn't save"
        key = ""
    }

    private func test() {
        guard let apiKey = KeyStore.load() else { testResult = "no key saved"; return }
        testing = true
        testResult = ""
        let client = LLMClient(config: .init(baseURL: settings.baseURL, model: settings.model, apiKey: apiKey))
        Task {
            do {
                let r = try await client.stream(system: "Reply with one word.", user: "Say ok.", maxTokens: 16) { _ in }
                testResult = "ok · first token \(r.firstTokenMs) ms · total \(r.totalMs) ms"
            } catch { testResult = error.localizedDescription }
            testing = false
        }
    }
}

/// Literal / Sharpen / Expand as three columns with a sliding ink plate under the picked one.
struct ModeSwitch: View {
    @Binding var mode: Mode
    @Namespace private var plate

    static func line(_ m: Mode) -> String {
        switch m {
        case .literal: "Your words, clean grammar."
        case .sharpen: "Expert terms, same scope."
        case .expand: "Adds what an expert would ask."
        }
    }

    var body: some View {
        HStack(spacing: 4) {
            ForEach(Mode.allCases) { m in
                let on = m == mode
                Button { withAnimation(Ink.quick) { mode = m } } label: {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(m.title).font(Ink.text(13, .medium))
                            .foregroundStyle(on ? Ink.inverse : Ink.ink)
                        Text(Self.line(m)).font(Ink.text(11))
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
