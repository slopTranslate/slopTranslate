import AppKit
import SwiftUI

// The main window: one place for everything, a sidebar on the left, the picked tab on the right.
// Every menu bar item opens this window at its tab; the window owns no state of its own beyond the tab.

/// Sidebar order. Cmd+1 ... Cmd+5 follow it.
enum HubTab: Int, CaseIterable, Identifiable {
    case home = 1, history, slopReport, settings, setup
    var id: Int { rawValue }
    var title: String {
        switch self {
        case .home: "Home"
        case .history: "History"
        case .slopReport: "Slop Report"
        case .settings: "Settings"
        case .setup: "Setup"
        }
    }
    var symbol: String {
        switch self {
        case .home: "house"
        case .history: "clock"
        case .slopReport: "percent"
        case .settings: "gearshape"
        case .setup: "checkmark.shield"
        }
    }
    /// "1" ... "5", for Cmd+N.
    var key: String { "\(rawValue)" }
}

/// The groups the Settings tab is split into, so nothing needs a long scroll.
enum SettingsPage: String, CaseIterable, Identifiable {
    case shortcut, model, dictionary, privacy, personality, general
    var id: String { rawValue }
    var title: String {
        switch self {
        case .shortcut: "Shortcut"
        case .model: "Model"
        case .dictionary: "Dictionary"
        case .privacy: "Privacy"
        case .personality: "Personality"
        case .general: "General"
        }
    }
}

/// What the main window shows. The last tab and Settings page are remembered across launches.
@MainActor
final class HubRouter: ObservableObject {
    static let shared = HubRouter(defaults: .standard)
    static let tabKey = "hub.lastTab"
    static let pageKey = "hub.settingsPage"
    private let defaults: UserDefaults?

    @Published var tab: HubTab { didSet { defaults?.set(tab.rawValue, forKey: Self.tabKey) } }
    @Published var settingsPage: SettingsPage { didSet { defaults?.set(settingsPage.rawValue, forKey: Self.pageKey) } }

    /// `defaults: nil` remembers nothing (design previews must never write the real app's defaults).
    init(defaults: UserDefaults?) {
        self.defaults = defaults
        tab = defaults.flatMap { HubTab(rawValue: $0.integer(forKey: Self.tabKey)) } ?? .home
        settingsPage = defaults.flatMap { $0.string(forKey: Self.pageKey).flatMap(SettingsPage.init) } ?? .shortcut
    }

    /// nil = open at the last tab.
    func open(_ target: HubTab?) { if let target { tab = target } }
    func open(_ page: SettingsPage) { settingsPage = page; tab = .settings }
}

/// Everything the window shows that comes from outside it. Live values come from the stores; previews inject theirs.
struct HubData {
    var entries: [HistoryEntry]
    var termsLearned: Int
    var now: Date? = nil
    var mic: Bool
    var ax: Bool
    /// Some provider can answer (a key, or a local model).
    var hasModel: Bool
    var hotkey: HotkeyChoice
    var weekStats: SlopStats? = nil
    var streamerUnlocked: Bool? = nil
    var isPreview = false
    var onClear: () -> Void = {}
    var onRunSetup: () -> Void = {}

    var permissionsOK: Bool { mic && ax }
    var keyLabel: String { hotkey == .fn ? "fn" : "⌥" }
}

/// The live window: binds the stores and polls permission state while open (macOS sends no change event).
struct HubLiveView: View {
    @ObservedObject var router: HubRouter
    var onRunSetup: () -> Void
    @ObservedObject private var store = HistoryStore.shared
    @ObservedObject private var settings = Settings.shared
    @State private var mic = Permission.microphone.granted
    @State private var ax = Permission.accessibility.granted
    private let timer = Timer.publish(every: 1, on: .main, in: .common).autoconnect()

    var body: some View {
        HubView(router: router, data: HubData(
            entries: store.entries, termsLearned: store.termsLearned, mic: mic, ax: ax,
            hasModel: !ModelRouter.chain(settings: settings).isEmpty, hotkey: settings.hotkey,
            onClear: { store.clear() }, onRunSetup: onRunSetup))
        .onReceive(timer) { _ in
            let m = Permission.microphone.granted, a = Permission.accessibility.granted
            if m != mic { mic = m }
            if a != ax { ax = a }
        }
    }
}

struct HubView: View {
    @ObservedObject var router: HubRouter
    let data: HubData
    static let size = NSSize(width: 780, height: 560)
    static let minSize = NSSize(width: 720, height: 500)
    static let sidebarWidth: CGFloat = 196
    @Namespace private var plate

    var body: some View {
        HStack(spacing: 0) {
            sidebar
                .frame(width: Self.sidebarWidth)
                .frame(maxHeight: .infinity)
                .background(Ink.ink.opacity(0.025))
            Rectangle().fill(Ink.hairline).frame(width: 1)
            pane
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                .clipped()
        }
        .frame(minWidth: Self.minSize.width, idealWidth: Self.size.width, maxWidth: .infinity,
               minHeight: Self.minSize.height, idealHeight: Self.size.height, maxHeight: .infinity)
        .background(Ink.surface)
        .background {
            // Cmd+, opens Settings from any tab (the main menu has it too; whichever sees it first wins).
            Button("") { router.tab = .settings }.keyboardShortcut(",", modifiers: .command)
                .opacity(0).allowsHitTesting(false)
        }
    }

    // MARK: - Sidebar

    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 0) {
            Group {
                // The wordmark (../brand/wordmark.svg): "slop" cut through, running into "Translate".
                if let mark = Bundle.main.image(forResource: "wordmark") {
                    Image(nsImage: { mark.isTemplate = true; return mark }()).resizable().renderingMode(.template)
                        .foregroundStyle(Ink.ink).frame(width: 128, height: 18)
                } else {
                    Text("slopTranslate").font(Ink.text(13, .semibold)).foregroundStyle(Ink.ink)
                }
            }
            .accessibilityLabel("slopTranslate")
            .padding(.horizontal, 22)
            .padding(.top, 52)
            .padding(.bottom, 20)

            VStack(spacing: 2) {
                ForEach(HubTab.allCases) { t in sidebarItem(t) }
            }
            .padding(.horizontal, 12)

            Spacer(minLength: 16)
            sidebarFooter.padding(.horizontal, 22).padding(.bottom, 20)
        }
    }

    private func sidebarItem(_ t: HubTab) -> some View {
        let on = router.tab == t
        let needsAttention = t == .setup && !data.permissionsOK
        return Button { withAnimation(Ink.quick) { router.tab = t } } label: {
            HStack(spacing: 10) {
                Image(systemName: t.symbol).font(.system(size: 13, weight: .medium))
                    .frame(width: 18)
                Text(t.title).font(Ink.text(13, on ? .medium : .regular))
                if needsAttention {
                    Circle().fill(on ? Ink.inverse : Ink.ink).frame(width: 6, height: 6)
                }
                Spacer(minLength: 4)
                Text("⌘\(t.key)").font(Ink.text(11).monospacedDigit())
                    .opacity(on ? 0.56 : 0.32)
            }
            .foregroundStyle(on ? Ink.inverse : Ink.ink.opacity(0.8))
            .padding(.horizontal, 10)
            .frame(height: 30)
            .background {
                if on {
                    RoundedRectangle(cornerRadius: 8, style: .continuous).fill(Ink.ink)
                        .matchedGeometryEffect(id: "plate", in: plate)
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .keyboardShortcut(KeyEquivalent(Character(t.key)), modifiers: .command)
        .help("\(t.title)  ⌘\(t.key)")
    }

    /// The one thing to remember, always in view: the key. Or what's broken, with the way to fix it.
    @ViewBuilder private var sidebarFooter: some View {
        if !data.permissionsOK {
            footerLink("Permissions needed", "Fix in Setup") { router.tab = .setup }
        } else if !data.hasModel {
            footerLink("No API key", "Pasting your raw words") { router.open(.model) }
        } else {
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 6) {
                    Text("Hold").foregroundStyle(Ink.secondary)
                    Keycap(label: data.keyLabel, size: 10)
                    Text("to talk").foregroundStyle(Ink.secondary)
                }
                Text("in any app").foregroundStyle(Ink.tertiary)
            }
            .font(Ink.text(12))
        }
    }

    private func footerLink(_ title: String, _ detail: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(alignment: .top, spacing: 8) {
                Circle().fill(Ink.ink).frame(width: 6, height: 6).padding(.top, 5)
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).font(Ink.text(12, .medium)).foregroundStyle(Ink.ink)
                    Text(detail).font(Ink.text(12)).foregroundStyle(Ink.tertiary)
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    // MARK: - Panes

    @ViewBuilder private var pane: some View {
        switch router.tab {
        case .home:
            HomePane(router: router, data: data)
        case .history:
            HistoryList(entries: data.entries, termsLearned: data.termsLearned, onClear: data.onClear,
                        onReport: { withAnimation(Ink.quick) { router.tab = .slopReport } }, now: data.now)
        case .slopReport:
            GeometryReader { g in
                ScrollView {
                    SlopReportView(previewStats: data.isPreview ? (data.weekStats ?? SlopStats.week(data.entries, now: data.now ?? Date())) : nil,
                                   fit: Self.reportScale(g.size))
                        .padding(.top, 40)
                }
                .scrollIndicators(.never)
            }
        case .settings:
            VStack(alignment: .leading, spacing: 0) {
                Text("Settings").inkHeading(24)
                    .padding(.horizontal, 32).padding(.top, 48).padding(.bottom, 14)
                PageStrip(page: $router.settingsPage).padding(.horizontal, 32)
                SettingsView(page: router.settingsPage, previewStreamerUnlocked: data.streamerUnlocked)
                    .id(router.settingsPage)
            }
        case .setup:
            SetupPane(router: router, data: data)
        }
    }

    /// The Slop Report card fits the pane: room for the top margin and the button row, never wider than the pane.
    static func reportScale(_ s: CGSize) -> CGFloat {
        let byHeight = (s.height - 40 - 20 - 32 - 28) / SlopReportCard.size.height
        let byWidth = (s.width - 64) / SlopReportCard.size.width
        return max(0.5, min(0.9, byHeight, byWidth))
    }
}

/// Settings groups as quiet text tabs; the picked one is ink with a 2 pt rule that sits on the section hairline.
private struct PageStrip: View {
    @Binding var page: SettingsPage
    @Namespace private var rule

    var body: some View {
        HStack(spacing: 22) {
            ForEach(SettingsPage.allCases) { p in
                let on = p == page
                Button { withAnimation(Ink.quick) { page = p } } label: {
                    VStack(spacing: 8) {
                        Text(p.title).font(Ink.text(13, on ? .medium : .regular))
                            .foregroundStyle(on ? Ink.ink : Ink.tertiary)
                        ZStack {
                            if on {
                                Rectangle().fill(Ink.ink).frame(height: 2)
                                    .matchedGeometryEffect(id: "rule", in: rule)
                            } else {
                                Color.clear.frame(height: 2)
                            }
                        }
                    }
                    .fixedSize()
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
            }
            Spacer(minLength: 0)
        }
    }
}

// MARK: - Home

private struct HomePane: View {
    @ObservedObject var router: HubRouter
    let data: HubData
    @ObservedObject private var settings = Settings.shared

    private var week: SlopStats { data.weekStats ?? SlopStats.week(data.entries, now: data.now ?? Date()) }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: 10) {
                    Text("Hold")
                    Keycap(label: data.keyLabel, size: 15, ink: Ink.ink)
                    Text("anywhere and talk.")
                }
                .inkHeading(24)
                Text("Let go and the expert prompt lands where your cursor is.")
                    .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                    .padding(.top, 8)

                if let issue {
                    issue.padding(.top, 20)
                }

                HStack(alignment: .top, spacing: 0) {
                    stat("\(data.entries.count)", data.entries.count == 1 ? "prompt" : "prompts")
                    stat("\(data.termsLearned)", "terms learned")
                    stat("\(week.slopPercent)%", "slop removed this week")
                }
                .padding(.top, 28)

                section("Mode") { ModeSwitch(mode: $settings.mode) }
                    .padding(.top, 24)

                section("Recent", action: data.entries.isEmpty ? nil : ("See all", { router.tab = .history })) {
                    if data.entries.isEmpty {
                        Text("Nothing yet. Your first prompt lands here, with what you said above it.")
                            .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                    } else {
                        VStack(spacing: 0) {
                            ForEach(Array(data.entries.prefix(3).enumerated()), id: \.element.id) { i, e in
                                if i > 0 { Rectangle().fill(Ink.hairline).frame(height: 1) }
                                RecentRow(entry: e, now: data.now ?? Date())
                            }
                        }
                    }
                }
            }
            .padding(.horizontal, 32)
            .padding(.top, 48)
            .padding(.bottom, 32)
        }
        .scrollIndicators(.automatic)
    }

    /// Something stops prompts from working: say it once, with the way to fix it.
    private var issue: AnyView? {
        if !data.permissionsOK {
            let missing = [data.mic ? nil : "Microphone", data.ax ? nil : "Accessibility"].compactMap { $0 }
            return AnyView(banner("\(missing.joined(separator: " and ")) not allowed yet", "Open Setup") { router.tab = .setup })
        }
        if !data.hasModel {
            return AnyView(banner("No API key, so it pastes your words as they are", "Add a key") { router.open(.model) })
        }
        return nil
    }

    private func banner(_ text: String, _ cta: String, action: @escaping () -> Void) -> some View {
        HStack(spacing: 10) {
            Circle().fill(Ink.ink).frame(width: 6, height: 6)
            Text(text).font(Ink.text(13)).foregroundStyle(Ink.ink).lineLimit(1)
            Spacer(minLength: 8)
            Button(cta, action: action).buttonStyle(InkButtonStyle(prominent: true, compact: true))
        }
        .padding(.leading, 14).padding(.trailing, 8)
        .frame(height: 44)
        .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(Ink.ink.opacity(0.8), lineWidth: 1))
    }

    private func stat(_ n: String, _ label: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(n).font(.system(size: 30, weight: .semibold).monospacedDigit()).tracking(-0.6).foregroundStyle(Ink.ink)
            Text(label).font(Ink.text(12)).foregroundStyle(Ink.tertiary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func section<C: View>(_ title: String, action: (String, () -> Void)? = nil,
                                  @ViewBuilder _ content: () -> C) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(alignment: .firstTextBaseline) {
                Text(title).font(Ink.text(13, .semibold)).foregroundStyle(Ink.ink)
                Spacer()
                if let action {
                    Button(action.0, action: action.1).buttonStyle(.plain)
                        .font(Ink.text(13)).foregroundStyle(Ink.secondary)
                }
            }
            content()
        }
        .padding(.vertical, 16)
        .overlay(alignment: .top) { Rectangle().fill(Ink.hairline).frame(height: 1) }
    }
}

/// One recent prompt: two lines of the result, where and when, and Copy.
private struct RecentRow: View {
    let entry: HistoryEntry
    let now: Date
    @State private var copied = false

    var body: some View {
        HStack(alignment: .top, spacing: 16) {
            VStack(alignment: .leading, spacing: 6) {
                Text(entry.output).font(Ink.text(13)).foregroundStyle(Ink.ink)
                    .lineLimit(2).lineSpacing(3)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Text(meta).font(Ink.text(12)).foregroundStyle(Ink.tertiary).lineLimit(1)
            }
            Button { copy() } label: {
                Text(copied ? "Copied" : "Copy").font(Ink.text(13, .medium))
                    .foregroundStyle(copied ? Ink.ink : Ink.secondary)
                    .frame(minWidth: 48, alignment: .trailing)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
        }
        .padding(.vertical, 12)
    }

    private var meta: String {
        let f = RelativeDateTimeFormatter()
        f.unitsStyle = .short
        let when = now.timeIntervalSince(entry.date) < 45 ? "just now" : f.localizedString(for: entry.date, relativeTo: now)
        let terms = entry.terms.isEmpty ? nil : "+\(entry.terms.count) \(entry.terms.count == 1 ? "term" : "terms")"
        return [entry.app, when, terms].compactMap { $0 }.joined(separator: " · ")
    }

    private func copy() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(entry.output, forType: .string)
        withAnimation(.easeOut(duration: 0.12)) { copied = true }
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { withAnimation { copied = false } }
    }
}

// MARK: - Setup & Permissions

private struct SetupPane: View {
    @ObservedObject var router: HubRouter
    let data: HubData
    @ObservedObject private var settings = Settings.shared

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                Text("Setup & Permissions").inkHeading(24)
                Text("Two permissions from macOS, and a model to think with. Nothing else.")
                    .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                    .padding(.top, 8).padding(.bottom, 24)

                VStack(spacing: 0) {
                    ForEach(Permission.allCases) { p in
                        let ok = p == .microphone ? data.mic : data.ax
                        row(done: ok, title: p.title, detail: p.why) {
                            if ok {
                                Text("Allowed").font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                            } else {
                                Button(p == .microphone ? "Allow" : "Open Settings") { p.request() }
                                    .buttonStyle(InkButtonStyle(prominent: true, compact: true))
                            }
                        }
                    }
                    row(done: data.hasModel, title: "Model",
                        detail: data.hasModel ? "\(settings.provider.name) · \(settings.model)"
                                              : "No API key yet. A free Cerebras key takes a minute.") {
                        Button(data.hasModel ? "Change" : "Add a key") { router.open(.model) }
                            .buttonStyle(InkButtonStyle(prominent: !data.hasModel, compact: true))
                    }
                    row(done: true, title: "Shortcut",
                        detail: settings.hotkey == .fn ? "Hold Fn (the Globe key) to talk." : "Hold Right Option to talk.") {
                        Button("Change") { router.open(.shortcut) }
                            .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                    }
                }
                .overlay(alignment: .bottom) { Rectangle().fill(Ink.hairline).frame(height: 1) }

                HStack(spacing: 14) {
                    Button("Run setup again", action: data.onRunSetup)
                        .buttonStyle(InkButtonStyle(prominent: false))
                    Text("Plays the first-run screen again. Nothing is reset.")
                        .font(Ink.text(12)).foregroundStyle(Ink.tertiary)
                }
                .padding(.top, 24)
            }
            .padding(.horizontal, 32)
            .padding(.top, 48)
            .padding(.bottom, 32)
        }
        .scrollIndicators(.automatic)
    }

    private func row<Trailing: View>(done: Bool, title: String, detail: String,
                                     @ViewBuilder trailing: () -> Trailing) -> some View {
        HStack(alignment: .center, spacing: 14) {
            ZStack {
                if done {
                    Circle().fill(Ink.ink)
                    DrawnCheck().stroke(Ink.inverse, style: StrokeStyle(lineWidth: 1.6, lineCap: .round, lineJoin: .round))
                        .frame(width: 10, height: 10)
                } else {
                    Circle().strokeBorder(Ink.ink.opacity(0.4), lineWidth: 1.2)
                }
            }
            .frame(width: 20, height: 20)
            VStack(alignment: .leading, spacing: 3) {
                Text(title).font(Ink.text(13, .medium)).foregroundStyle(Ink.ink)
                Text(detail).font(Ink.text(12)).foregroundStyle(Ink.secondary)
                    .lineLimit(2).fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 12)
            trailing()
        }
        .padding(.vertical, 14)
        .overlay(alignment: .top) { Rectangle().fill(Ink.hairline).frame(height: 1) }
    }
}

// MARK: - App icon

/// The Dock icon while the main window is open: the bundle's AppIcon.icns (../brand), the word "slop" cut through.
@MainActor
enum AppIcon {
    /// The sharpest representation of the bundle icon, sized to its pixels so SwiftUI never upscales a small one.
    static let image: NSImage? = {
        guard let icns = Bundle.main.image(forResource: "AppIcon") else { return nil }
        let reps = icns.representations.sorted { $0.pixelsWide > $1.pixelsWide }
        guard let best = reps.first else { return icns }
        let img = NSImage(size: NSSize(width: best.pixelsWide, height: best.pixelsHigh))
        reps.forEach { img.addRepresentation($0) }
        return img
    }()

    static var view: some View {
        Group {
            if let img = image { Image(nsImage: img).resizable().interpolation(.high) } else { Color.black }
        }
        .frame(width: 1024, height: 1024)
    }
}
