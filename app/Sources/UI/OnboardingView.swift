import SwiftUI
import UniformTypeIdentifiers

/// What onboarding needs to know. Live values come from `Permission` and `KeyStore`; previews inject their own.
struct OnboardingState: Equatable {
    var mic: Bool
    var ax: Bool
    var axAsked = false
    /// A key existed when onboarding opened: the "Give it a brain" step never shows.
    var hadKey = true
    /// The brain step is finished (key checked and saved, or skipped).
    var brainDone = false
    static var current: OnboardingState {
        .init(mic: Permission.microphone.granted, ax: Permission.accessibility.granted, hadKey: KeyStore.load() != nil)
    }
}

/// The steps, named by what they unlock.
enum OnboardingStep: Int, CaseIterable, Identifiable {
    case hear, type, brain
    var id: Int { rawValue }
    var title: String {
        switch self {
        case .hear: "Let it hear you"
        case .type: "Let it type for you"
        case .brain: "Give it a brain"
        }
    }
    var doneLine: String {
        switch self {
        case .hear: "It can hear you"
        case .type: "It can type for you"
        case .brain: "It has a brain"
        }
    }
    var body: String {
        switch self {
        case .hear: "Hold a key and talk. Speech is turned into text on this Mac."
        case .type: "It pastes the prompt wherever your cursor is, in any app."
        case .brain: "A free Cerebras key turns your words into expert prompts in under a second."
        }
    }
}

/// One black screen: the promise, the morph playing on a loop, then one step at a time. Finished steps collapse
/// into a checked line; the last one hands off to the menu bar and a hint pill. No in-window try box: you try it
/// in your own app.
struct OnboardingView: View {
    let onDone: () -> Void
    var onHandoff: () -> Void = {}
    var preview: OnboardingState? = nil
    /// Fixed loop phase (seconds) for previews; nil = live.
    var loopTime: Double? = nil
    var previewKeyText = ""
    var previewKeyError: String? = nil

    @ObservedObject private var settings = Settings.shared
    @State private var live = OnboardingState.current
    @State private var key = ""
    @State private var keyError: String?
    @State private var checking = false
    /// Something was still to do when the window opened: finishing it plays the handoff.
    @State private var hadWork = OnboardingState.current.mic == false || OnboardingState.current.ax == false
        || OnboardingState.current.hadKey == false
    @State private var handedOff = false
    private let timer = Timer.publish(every: 0.5, on: .main, in: .common).autoconnect()

    static let height: CGFloat = 560
    /// The opener. Founder pick pending: previews render both.
    static let taglines = ["You write the slop. We do the rest.", "Your job: slop prompts. Our job: the rest."]
    static var tagline = taglines[0]

    private var state: OnboardingState { preview ?? live }
    private var keyLabel: String { settings.hotkey == .fn ? "fn" : "right ⌥" }

    private var steps: [OnboardingStep] { state.hadKey ? [.hear, .type] : [.hear, .type, .brain] }
    private func isDone(_ s: OnboardingStep) -> Bool {
        switch s {
        case .hear: state.mic
        case .type: state.ax
        case .brain: state.brainDone
        }
    }
    private var current: OnboardingStep? { steps.first { !isDone($0) } }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(Self.tagline)
                .inkHeading(30)
                .lineLimit(1).minimumScaleFactor(0.8)
                .fixedSize(horizontal: false, vertical: true)
            MorphLoop(time: loopTime)
                .frame(width: 560, height: 150)
                .padding(.top, 8)
            Color.clear.frame(height: 32)
            VStack(alignment: .leading, spacing: 12) {
                ForEach(steps.filter(isDone)) { s in doneLine(s).transition(.opacity) }
            }
            .padding(.bottom, steps.contains(where: isDone) ? 28 : 0)
            Group {
                if let s = current { stepView(s).id(s) } else { handoff }
            }
            .transition(.asymmetric(insertion: .opacity.combined(with: .offset(y: 12)), removal: .opacity))
            // What's still ahead, as quiet open dots: the screen reads as a short path, not a lonely button.
            // Hidden while the Accessibility guide is open: it fills the screen and says what happens next.
            let ahead = current == .type && state.axAsked ? [] : steps.filter { !isDone($0) && $0 != current }
            if !ahead.isEmpty {
                VStack(alignment: .leading, spacing: 12) {
                    ForEach(ahead) { s in
                        HStack(spacing: 10) {
                            Circle().strokeBorder(Ink.ink.opacity(0.24), lineWidth: 1.2).frame(width: 16, height: 16)
                            Text(s.title).font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                        }
                    }
                }
                .padding(.top, 36)
                .transition(.opacity)
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 40)
        .padding(.top, 52)
        .padding(.bottom, 40)
        .frame(width: 640, height: Self.height, alignment: .topLeading)
        .background(Ink.surface)
        .environment(\.colorScheme, .dark)
        .animation(Ink.spring, value: current)
        .onReceive(timer) { _ in
            guard preview == nil else { return }
            let now = OnboardingState.current
            if now.mic != live.mic || now.ax != live.ax {
                withAnimation(Ink.spring) { live.mic = now.mic; live.ax = now.ax }
            }
            if current == nil, hadWork, !handedOff {
                handedOff = true
                settings.onboarded = true
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.6) { onHandoff() }
            }
        }
        .onAppear { if preview != nil { key = previewKeyText; keyError = previewKeyError } }
    }

    // MARK: - Pieces

    private func doneLine(_ s: OnboardingStep) -> some View {
        HStack(spacing: 10) {
            CheckDot()
            Text(s.doneLine).font(Ink.text(13)).foregroundStyle(Ink.secondary)
        }
    }

    private func stepView(_ s: OnboardingStep) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(s.title).inkHeading(24)
            Text(s.body).font(Ink.text(14)).foregroundStyle(Ink.secondary)
                .fixedSize(horizontal: false, vertical: true)
            Group {
                switch s {
                case .hear:
                    Button("Allow microphone") { Permission.microphone.request() }
                        .buttonStyle(InkButtonStyle())
                        .keyboardShortcut(.defaultAction)
                case .type: typeActions
                case .brain: brainActions
                }
            }
            .padding(.top, 14)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder private var typeActions: some View {
        if state.axAsked {
            VStack(alignment: .leading, spacing: 18) {
                HStack(alignment: .center, spacing: 16) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("Turn on slopTranslate in the list.").font(Ink.text(14, .medium)).foregroundStyle(Ink.ink)
                        Text("Not listed? Drag this into it.").font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                    }
                    Spacer(minLength: 8)
                    AppTile()
                }
                HStack(spacing: 14) {
                    Button("Open the list again") { Permission.accessibility.request() }
                        .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                    WaitingLine()
                    Text("Moves on by itself").font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                }
            }
        } else {
            Button("Open Accessibility settings") {
                Permission.accessibility.request()
                withAnimation(Ink.spring) { live.axAsked = true }
            }
            .buttonStyle(InkButtonStyle())
            .keyboardShortcut(.defaultAction)
        }
    }

    private var brainActions: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 12) {
                InkField(placeholder: "Paste your key", text: $key, mono: false, secure: true, onSubmit: checkKey)
                    .frame(width: 300)
                    .onChange(of: key) { _, k in if k.trimmingCharacters(in: .whitespaces).count >= 24 { checkKey() } }
                Link(destination: URL(string: "https://cloud.cerebras.ai")!) {
                    HStack(spacing: 4) {
                        Text("Get a free key")
                        Image(systemName: "arrow.up.right").font(.system(size: 10, weight: .semibold))
                    }
                    .font(Ink.text(13, .medium)).foregroundStyle(Ink.ink)
                }
            }
            HStack(spacing: 14) {
                if checking {
                    WaitingLine()
                    Text("Checking the key").font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                } else if let keyError {
                    Text(keyError).font(Ink.text(13)).foregroundStyle(Ink.secondary)
                } else {
                    Text("Without a key it pastes your words as you said them.").font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                }
                Spacer(minLength: 8)
                Button("Skip for now") { withAnimation(Ink.spring) { live.brainDone = true } }
                    .buttonStyle(.plain).font(Ink.text(13)).foregroundStyle(Ink.tertiary)
            }
            .frame(width: 560)
        }
    }

    private var handoff: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 12) {
                CheckDot(size: 22)
                Text("You're set. Try it in any app.").inkHeading(24)
            }
            HStack(spacing: 6) {
                Text("Hold")
                Keycap(label: keyLabel, size: 11)
                Text("in any app and say what you want.")
            }
            .font(Ink.text(14)).foregroundStyle(Ink.secondary)
            .padding(.leading, 34)
            if !hadWork && preview == nil {
                Button("Close") { settings.onboarded = true; onDone() }
                    .buttonStyle(InkButtonStyle())
                    .keyboardShortcut(.defaultAction)
                    .padding(.top, 14).padding(.leading, 34)
            }
        }
    }

    /// Checks the key with one models call (no tokens spent), saves it, and moves on.
    private func checkKey() {
        let k = key.trimmingCharacters(in: .whitespacesAndNewlines)
        guard preview == nil, !k.isEmpty, !checking else { return }
        guard let url = URL(string: settings.baseURL.trimmingCharacters(in: CharacterSet(charactersIn: "/")) + "/models") else { return }
        var req = URLRequest(url: url, timeoutInterval: 8)
        req.setValue("Bearer \(k)", forHTTPHeaderField: "Authorization")
        checking = true; keyError = nil
        Task { @MainActor in
            defer { checking = false }
            do {
                let (_, resp) = try await URLSession.shared.data(for: req)
                let code = (resp as? HTTPURLResponse)?.statusCode ?? 0
                if (200..<300).contains(code), KeyStore.save(k) {
                    UserDefaults.standard.set("\(settings.baseURL)|\(settings.model)", forKey: "ui.verifiedModel")
                    withAnimation(Ink.spring) { live.brainDone = true }
                } else if code == 401 || code == 403 {
                    keyError = "That key didn't work. Check it and paste again."
                } else {
                    keyError = "Cerebras answered \(code). Try again in a moment."
                }
            } catch {
                keyError = "Couldn't reach Cerebras. Check your connection."
            }
        }
    }
}

// MARK: - The morph on a loop

/// The real pill, frozen on a looping clock: your words hold, the prompt types in and pushes them out,
/// a 1.5 s pause on the result, fade, again (~6 s).
struct MorphLoop: View {
    var time: Double? = nil

    static let said = "uh so the jump is like way too floaty bro, make it feel like celeste"
    static let prompt = "The jump feels floaty. Make it tight and responsive, like Celeste, with the platformer tools "
        + "that fit: a faster fall, variable jump height, coyote time."
    /// Your words hold, the slop drips at 1.1 s, the prompt types in at 2.0 s.
    static let dripAt = 1.1
    static let morphAt = 2.0
    static let base = Date(timeIntervalSinceReferenceDate: 0)
    @MainActor static let model: PillModel = {
        let m = PillModel()
        m.stage(.streaming, partial: said, prompt: prompt, morphStart: base.addingTimeInterval(morphAt),
                dripAt: base.addingTimeInterval(dripAt))
        return m
    }()
    @MainActor static var resultAt: Double { model.morphEnd.timeIntervalSince(base) }
    @MainActor static var period: Double { resultAt + 1.5 + 0.45 + 0.75 }
    @State private var start = Date()

    var body: some View {
        if let time { frame(time) }
        else {
            TimelineView(.animation) { ctx in
                frame(ctx.date.timeIntervalSince(start).truncatingRemainder(dividingBy: Self.period))
            }
        }
    }

    private func frame(_ t: Double) -> some View {
        let fadeIn = min(max(t / 0.35, 0), 1)
        let outStart = Self.resultAt + 1.5
        let fadeOut = 1 - min(max((t - outStart) / 0.45, 0), 1)
        return PillView(model: Self.model, frozen: Self.base.addingTimeInterval(t), alwaysShowMode: true)
            .opacity(fadeIn * fadeOut)
    }
}

// MARK: - Small pieces

/// A filled ink dot with a check: a finished step.
private struct CheckDot: View {
    var size: CGFloat = 16
    var body: some View {
        ZStack {
            Circle().fill(Ink.ink)
            DrawnCheck().stroke(Ink.inverse, style: StrokeStyle(lineWidth: size / 9, lineCap: .round, lineJoin: .round))
                .frame(width: size * 0.5, height: size * 0.5)
        }
        .frame(width: size, height: size)
    }
}

/// A short hairline with a light running along it: "waiting", without a spinner.
private struct WaitingLine: View {
    var body: some View {
        TimelineView(.animation) { ctx in
            let x = ctx.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 1.4) / 1.4
            Rectangle().fill(Ink.ink.opacity(0.16)).frame(width: 40, height: 1)
                .overlay {
                    LinearGradient(colors: [Ink.ink.opacity(0), Ink.ink, Ink.ink.opacity(0)], startPoint: .leading, endPoint: .trailing)
                        .frame(width: 16).offset(x: (x * 1.4 - 0.7) * 40)
                }
                .clipped()
        }
        .frame(width: 40, height: 8)
    }
}

/// The app itself as a drag source, for System Settings' Accessibility list.
private struct AppTile: View {
    var body: some View {
        HStack(spacing: 8) {
            RoundedRectangle(cornerRadius: 6, style: .continuous).fill(Color.black)
                .overlay(SettleWave().stroke(.white, style: StrokeStyle(lineWidth: 1.3, lineCap: .round))
                    .frame(width: 15, height: 7))
                .overlay(RoundedRectangle(cornerRadius: 6, style: .continuous).strokeBorder(.white.opacity(0.16), lineWidth: 1))
                .frame(width: 24, height: 24)
            Text("slopTranslate").font(Ink.text(13, .medium)).foregroundStyle(Ink.ink).fixedSize()
        }
        .padding(.leading, 6).padding(.trailing, 12).frame(height: 36)
        .background(RoundedRectangle(cornerRadius: 9, style: .continuous).fill(Ink.raised))
        .overlay(RoundedRectangle(cornerRadius: 9, style: .continuous).strokeBorder(Ink.hairline, lineWidth: 1))
        .onDrag { NSItemProvider(object: Bundle.main.bundleURL as NSURL) }
        .help("Drag into System Settings > Privacy & Security > Accessibility")
    }
}
