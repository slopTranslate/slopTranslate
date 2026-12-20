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
    @State private var streamerOn = Personality.streamerOn
    @State private var editingModel = false
    @State private var keyTick = 0          // bumps after a save so key-dependent rows re-read the key files
    @State private var localModels: [String]? = nil
    @State private var probing = false
    @ObservedObject private var dictionary = DictionaryStore.shared
    @State private var newHeard = ""
    @State private var newMeant = ""
    var previewEditing = false
    /// nil = the standalone all-in-one scroll; a page = one group inside the main window.
    var page: SettingsPage? = nil
    var previewStreamerUnlocked: Bool? = nil

    private var provider: String { settings.provider.name }
    private var hasKey: Bool { _ = keyTick; return settings.provider.isLocal || KeyStore.hasKey(settings.provider) }

    /// "Connected" once a test (or onboarding's key check) passed for this exact base URL + model.
    private var status: String {
        guard hasKey else { return "No API key" }
        if settings.model.isEmpty { return "No model" }
        return UserDefaults.standard.string(forKey: "ui.verifiedModel") == "\(settings.baseURL)|\(settings.model)"
            ? "Connected" : (settings.provider.isLocal ? "Local" : "Key saved")
    }

    /// The other providers a request falls back to, in order (only those with a key or a local model).
    private var failoverNames: [String] {
        _ = keyTick
        return ModelRouter.chain(settings: settings).map(\.provider).filter { $0 != settings.provider }.map(\.name)
    }

    private func urlBinding(_ p: ProviderID) -> Binding<String> {
        Binding(get: { settings.baseURL(p) }, set: { settings.setBaseURL($0, for: p) })
    }
    private func modelBinding(_ p: ProviderID) -> Binding<String> {
        Binding(get: { settings.hasCustomModel(p) || p.defaultModel.isEmpty ? settings.model(p) : "" },
                set: { settings.setModel($0, for: p) })
    }

    private var modelRow: some View {
        HStack(spacing: 0) {
            Text(provider).foregroundStyle(Ink.ink)
            Text("  ·  ").foregroundStyle(Ink.tertiary)
            Text(settings.model.isEmpty ? "no model" : settings.model).font(Ink.mono(12)).foregroundStyle(Ink.secondary)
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
                if let page {
                    pageContent(page)
                } else {
                    Text("Settings").inkHeading(24).padding(.bottom, 16)
                    talkSection
                    modeSection
                    modelSection
                    section("General", last: true) {
                        launchRow
                        projectFilesRow
                        if streamerUnlocked { streamerRow }
                    }
                }
            }
            .padding(.horizontal, 32)
            .padding(.top, page == nil ? 40 : 0)
            .padding(.bottom, 32)
        }
        .scrollIndicators(page == nil ? .never : .automatic)
        .frame(width: page == nil ? 520 : nil, height: page == nil ? 640 : nil)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(Ink.surface)
        .onChange(of: streamerOn) { _, on in on ? StreamerOverlay.shared.show() : StreamerOverlay.shared.hide() }
        .onChange(of: launchAtLogin) { _, on in
            do { on ? try SMAppService.mainApp.register() : try SMAppService.mainApp.unregister() }
            catch { launchAtLogin = !on }
        }
        .onAppear {
            // On its own page the model editor is the whole point, so it opens expanded.
            if previewEditing || page == .model { editingModel = true }
            // The menu bar can toggle Streamer mode while this view lives in the main window: re-read it.
            if previewStreamerUnlocked == nil { streamerOn = Personality.streamerOn }
        }
    }

    /// One Settings page inside the main window (the window draws the "Settings" heading and the page strip).
    @ViewBuilder private func pageContent(_ page: SettingsPage) -> some View {
        switch page {
        case .shortcut:
            talkSection
            modeSection
        case .model:
            modelSection
        case .dictionary:
            dictionaryPage
        case .privacy:
            section("", last: true) {
                projectFilesRow
                infoRow("History", "Kept on this Mac only.", path: "~/Library/Application Support/slopTranslate/history.json")
                infoRow("Dictionary", "Only word pairs, on this Mac.", path: "~/Library/Application Support/slopTranslate/dictionary.json")
                infoRow("API keys", "Plain files only your user can read.", path: "~/.config/sloptranslate/")
                infoRow("Speech", "Turned into text by macOS. Only the text goes to your model.", path: nil)
            }
        case .personality:
            section("", last: true) {
                if streamerUnlocked {
                    streamerRow
                } else {
                    HStack(alignment: .top) {
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Streamer mode").font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                            Text("Locked. It unlocks when you say the right words.")
                                .font(Ink.text(12)).foregroundStyle(Ink.tertiary).fixedSize(horizontal: false, vertical: true)
                        }
                        Spacer(minLength: 16)
                        Image(systemName: "lock").font(.system(size: 12, weight: .medium)).foregroundStyle(Ink.tertiary)
                            .frame(width: 36, height: 20)
                    }
                }
            }
        case .general:
            section("", last: true) {
                launchRow
                infoRow("Version", Self.version, path: nil)
            }
        }
    }

    private var streamerUnlocked: Bool { previewStreamerUnlocked ?? Personality.streamerUnlocked }
    static var version: String {
        let v = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        return v.map { "slopTranslate \($0)" } ?? "slopTranslate (dev build)"
    }

    private func infoRow(_ label: String, _ value: String, path: String?) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            Text(label).font(Ink.text(13)).foregroundStyle(Ink.tertiary).frame(width: 64, alignment: .leading)
            VStack(alignment: .leading, spacing: 3) {
                Text(value).font(Ink.text(13)).foregroundStyle(Ink.ink).fixedSize(horizontal: false, vertical: true)
                if let path { Text(path).font(Ink.mono(11)).foregroundStyle(Ink.tertiary).textSelection(.enabled) }
            }
        }
    }

    private var talkSection: some View {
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
            HStack(spacing: 6) {
                Keycap(label: settings.hotkey == .fn ? "fn" : "⌥", size: 10)
                Keycap(label: "z", size: 10)
                Text("within 10 s puts back your own words.").foregroundStyle(Ink.tertiary)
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
    }

    private var modeSection: some View {
        section("Mode") { ModeSwitch(mode: $settings.mode) }
    }

    private var modelSection: some View {
        section(page == nil ? "Model" : "") {
            modelRow
            if editingModel {
                VStack(alignment: .leading, spacing: 10) {
                    labeled("Provider") {
                        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: 4), spacing: 6) {
                            ForEach(ProviderID.pickerOrder) { p in providerTile(p) }
                        }
                    }
                    if settings.provider == .cerebras {
                        labeled("Tier") {
                            HStack(spacing: 6) { ForEach(CerebrasTier.allCases) { tierTile($0) } }
                        }
                    }
                    if !settings.provider.isLocal {
                        labeled("API key") {
                            HStack(spacing: 8) {
                                InkField(placeholder: hasKey ? "Paste a key to replace it" : "Paste your \(provider) key",
                                         text: $key, secure: true, onSubmit: saveKey)
                                Button("Save", action: saveKey)
                                    .buttonStyle(InkButtonStyle(prominent: !key.isEmpty, compact: true))
                                    .disabled(key.isEmpty)
                            }
                        }
                    }
                    labeled("Base URL") {
                        InkField(placeholder: settings.provider.defaultBaseURL.isEmpty ? "https://…/v1" : settings.provider.defaultBaseURL,
                                 text: urlBinding(settings.provider))
                    }
                    labeled("Model") {
                        HStack(spacing: 8) {
                            InkField(placeholder: settings.provider == .cerebras ? settings.cerebrasTier.model : settings.provider.modelPlaceholder,
                                     text: modelBinding(settings.provider))
                            if settings.provider.isLocal {
                                Button(probing ? "Looking…" : "Find", action: probeLocal)
                                    .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                                    .disabled(probing)
                            }
                        }
                    }
                    if settings.provider.isLocal, let models = localModels {
                        Text(models.isEmpty ? "\(provider) isn't running at \(settings.baseURL)."
                                            : "Running · \(models.prefix(4).joined(separator: ", "))\(models.count > 4 ? " …" : "")")
                            .font(Ink.text(12)).foregroundStyle(Ink.secondary).lineLimit(2)
                            .padding(.leading, 76)
                    }
                    HStack(spacing: 12) {
                        Color.clear.frame(width: 64, height: 1)
                        Button(testing ? "Testing…" : "Test connection", action: test)
                            .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                            .disabled(testing)
                        Text(testResult).font(Ink.text(13)).foregroundStyle(Ink.secondary).lineLimit(2)
                        Spacer(minLength: 0)
                        if settings.provider != .cerebras || settings.baseURL != Settings.defaultBaseURL || settings.hasCustomModel(.cerebras) {
                            Button("Reset to Cerebras") {
                                settings.setBaseURL("", for: .cerebras)
                                settings.setModel("", for: .cerebras)
                                settings.provider = .cerebras
                                testResult = ""
                            }
                            .buttonStyle(.plain).font(Ink.text(13)).foregroundStyle(Ink.secondary)
                        }
                    }
                    HStack(alignment: .top) {
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Fail over when busy").font(Ink.text(13)).foregroundStyle(Ink.ink)
                            Text(failoverNames.isEmpty
                                 ? "Add a second key (Groq is free) and a rate limit never costs you a prompt."
                                 : "On a rate limit or outage, tries \(failoverNames.joined(separator: ", ")).")
                                .font(Ink.text(12)).foregroundStyle(Ink.secondary).fixedSize(horizontal: false, vertical: true)
                        }
                        Spacer(minLength: 16)
                        InkSwitch(isOn: $settings.failover)
                    }
                    .padding(.leading, 76)
                    if !settings.provider.isLocal {
                        Text("Key stored in \(Text(keyPath).font(Ink.mono(12)))")
                            .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                            .padding(.leading, 76)
                    }
                }
                .transition(.opacity.combined(with: .move(edge: .top)))
            }
        }
    }

    // MARK: - Dictionary

    private var dictionaryPage: some View {
        Group {
            section("") {
                Text("Words slopTranslate learned from your fixes, and words you added. Only these word pairs are kept, on this Mac.")
                    .font(Ink.text(13)).foregroundStyle(Ink.secondary).fixedSize(horizontal: false, vertical: true)
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("Learn from my fixes").font(Ink.text(13)).foregroundStyle(Ink.ink)
                        Text("When you fix a word it pasted, it remembers it.")
                            .font(Ink.text(12)).foregroundStyle(Ink.secondary).fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer(minLength: 16)
                    InkSwitch(isOn: $settings.learnFixes)
                }
            }
            section("") {
                HStack(spacing: 8) {
                    InkField(placeholder: "Heard (optional)", text: $newHeard, mono: false, onSubmit: addWord)
                    Image(systemName: "arrow.right").font(.system(size: 11, weight: .medium)).foregroundStyle(Ink.tertiary)
                    InkField(placeholder: "Should be", text: $newMeant, mono: false, onSubmit: addWord)
                    Button("Add", action: addWord)
                        .buttonStyle(InkButtonStyle(prominent: canAddWord, compact: true))
                        .disabled(!canAddWord)
                }
            }
            section("", last: true) {
                if dictionary.entries.isEmpty {
                    Text("Nothing yet. Fix a word in something it pasted, or add one here.")
                        .font(Ink.text(13)).foregroundStyle(Ink.tertiary).fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                } else {
                    VStack(alignment: .leading, spacing: 0) {
                        ForEach(Array(dictionary.entries.reversed().enumerated()), id: \.element.id) { i, e in
                            dictionaryRow(e).overlay(alignment: .top) {
                                if i > 0 { Rectangle().fill(Ink.hairline).frame(height: 1) }
                            }
                        }
                    }
                }
            }
        }
    }

    private func dictionaryRow(_ e: DictionaryEntry) -> some View {
        HStack(spacing: 10) {
            HStack(spacing: 6) {
                if !e.heard.isEmpty {
                    Text(e.heard).foregroundStyle(Ink.secondary)
                    Text("→").foregroundStyle(Ink.tertiary)
                }
                Text(e.meant).foregroundStyle(Ink.ink)
            }
            .font(Ink.text(13))
            .lineLimit(1)
            .truncationMode(.middle)
            Spacer(minLength: 8)
            Text(e.source.rawValue).font(Ink.text(11)).foregroundStyle(Ink.tertiary)
            Button { withAnimation(Ink.quick) { dictionary.remove(e.id) } } label: {
                Image(systemName: "xmark").font(.system(size: 10, weight: .medium)).foregroundStyle(Ink.secondary)
                    .frame(width: 24, height: 24).contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .help("Remove")
            .accessibilityLabel(e.heard.isEmpty ? "Remove \(e.meant)" : "Remove \(e.heard) to \(e.meant)")
        }
        .frame(minHeight: 36)
    }

    private var canAddWord: Bool { !newMeant.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    private func addWord() {
        guard canAddWord else { return }
        withAnimation(Ink.quick) { _ = dictionary.add(heard: newHeard, meant: newMeant, source: .added) }
        newHeard = ""
        newMeant = ""
    }

    private var launchRow: some View {
        HStack {
            Text("Launch at login").font(Ink.text(13)).foregroundStyle(Ink.ink)
            Spacer()
            InkSwitch(isOn: $launchAtLogin)
        }
    }

    private var projectFilesRow: some View {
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

    private var streamerRow: some View {
        HStack(alignment: .top) {
            VStack(alignment: .leading, spacing: 4) {
                Text("Streamer mode").font(Ink.text(13)).foregroundStyle(Ink.ink)
                Text("A window OBS can capture: what you said next to what the AI got.")
                    .font(Ink.text(12)).foregroundStyle(Ink.secondary).fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 16)
            InkSwitch(isOn: $streamerOn)
        }
    }

    // MARK: - Pieces

    private func section<C: View>(_ title: String, last: Bool = false, @ViewBuilder _ content: () -> C) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            // An empty title: the page strip above already names the group.
            if !title.isEmpty { Text(title).font(Ink.text(13, .semibold)).foregroundStyle(Ink.ink) }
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

    private var keyPath: String {
        settings.provider == .cerebras ? "~/.config/sloptranslate/key" : "~/.config/sloptranslate/keys/\(settings.provider.rawValue)"
    }

    /// Same tile language as the hotkey tiles: hairline card, wash + ink border when picked.
    private func choiceTile(title: String, detail: String, on: Bool, action: @escaping () -> Void) -> some View {
        Button { withAnimation(Ink.quick) { action() } } label: {
            VStack(alignment: .leading, spacing: 1) {
                Text(title).font(Ink.text(12, .medium)).foregroundStyle(Ink.ink).lineLimit(1)
                Text(detail).font(Ink.text(10)).foregroundStyle(Ink.tertiary).lineLimit(1)
            }
            .padding(.horizontal, 9)
            .frame(maxWidth: .infinity, minHeight: 40, alignment: .leading)
            .background(RoundedRectangle(cornerRadius: 8, style: .continuous).fill(on ? Ink.wash : .clear))
            .overlay(RoundedRectangle(cornerRadius: 8, style: .continuous)
                .strokeBorder(on ? Ink.ink.opacity(0.8) : Ink.hairline, lineWidth: 1))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    private func providerTile(_ p: ProviderID) -> some View {
        _ = keyTick
        let detail = !p.isLocal && KeyStore.hasKey(p) ? "key saved" : p.blurb
        return choiceTile(title: p.name, detail: detail, on: settings.provider == p) {
            settings.provider = p
            testResult = ""
            localModels = nil
            if p.isLocal { probeLocal() }
        }
    }

    private func tierTile(_ t: CerebrasTier) -> some View {
        choiceTile(title: t.title, detail: t.blurb, on: settings.cerebrasTier == t && !settings.hasCustomModel(.cerebras)) {
            settings.setModel("", for: .cerebras)
            settings.cerebrasTier = t
        }
    }

    /// Local servers: list their models, and fill the model name when it's empty.
    private func probeLocal() {
        let p = settings.provider
        probing = true
        Task {
            let models = await LLMClient(config: .init(endpoint: settings.endpoint(p))).listModels()
            localModels = models ?? []
            if settings.model(p).isEmpty, let first = models?.first { settings.setModel(first, for: p) }
            probing = false
        }
    }

    private func saveKey() {
        let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        testResult = KeyStore.save(trimmed, for: settings.provider) ? "Key saved" : "Couldn't save the key"
        keyTick += 1
        key = ""
    }

    private func test() {
        let ep = settings.endpoint(settings.provider)
        guard ModelRouter.isUsable(ep) else {
            testResult = ep.model.isEmpty ? "Name a model first" : (ep.baseURL.isEmpty ? "Add a base URL" : "No key saved")
            return
        }
        testing = true
        testResult = ""
        let client = LLMClient(config: .init(endpoint: ep, firstTokenTimeout: 8))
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
