import Combine
import SwiftUI
import UniformTypeIdentifiers

/// What onboarding needs to know about permissions. Live values come from `Permission`; previews inject their own.
struct OnboardingState: Equatable {
    var mic: Bool
    var ax: Bool
    var axAsked = false
    static var current: OnboardingState { .init(mic: Permission.microphone.granted, ax: Permission.accessibility.granted) }
    var ready: Bool { mic && ax }
}

/// One fixed screen: the promise, two numbered switches with live ticks, then a try-it box.
struct OnboardingView: View {
    let onDone: () -> Void
    var preview: OnboardingState? = nil
    var previewPractice: HistoryEntry? = nil

    @ObservedObject private var settings = Settings.shared
    @ObservedObject private var speech = SpeechService.shared
    @ObservedObject private var history = HistoryStore.shared
    @State private var live = OnboardingState.current
    @State private var practice = ""
    @State private var practiceStart = Date()
    @FocusState private var practiceFocused: Bool
    private let timer = Timer.publish(every: 0.5, on: .main, in: .common).autoconnect()

    private var state: OnboardingState { preview ?? live }
    private var practiceEntry: HistoryEntry? {
        previewPractice ?? (preview == nil ? history.entries.first { $0.date > practiceStart } : nil)
    }
    private var keyLabel: String { settings.hotkey == .fn ? "fn" : "right ⌥" }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            SettleWave().stroke(Ink.ink, style: StrokeStyle(lineWidth: 1.6, lineCap: .round, lineJoin: .round))
                .frame(width: 44, height: 14)
                .padding(.bottom, 20)
            Text("Hold a key.\nSay it sloppy.\nGet an expert prompt.")
                .inkHeading(32)
                .lineSpacing(2)
                .fixedSize(horizontal: false, vertical: true)
            Text("Two switches, then a five-second try.")
                .font(Ink.text(14)).foregroundStyle(Ink.secondary)
                .padding(.top, 12)

            VStack(spacing: 0) {
                row(1, .microphone, granted: state.mic)
                Rectangle().fill(Ink.hairline).frame(height: 1)
                row(2, .accessibility, granted: state.ax)
                Rectangle().fill(Ink.hairline).frame(height: 1)
            }
            .padding(.top, 32)

            tryIt.padding(.top, 16)

            Spacer(minLength: 0)
            HStack(alignment: .center) {
                if KeyStore.load() == nil && preview == nil || preview != nil && previewPractice == nil {
                    Text("No API key yet. Add one in Settings for rewrites.")
                        .font(Ink.mono(11)).foregroundStyle(Ink.tertiary)
                }
                Spacer()
                Button(practiceEntry == nil ? "Skip the try" : "Done") { settings.onboarded = true; onDone() }
                    .buttonStyle(InkButtonStyle(prominent: practiceEntry != nil))
                    .keyboardShortcut(.defaultAction)
                    .disabled(!state.ready)
            }
        }
        .padding(.horizontal, 40)
        .padding(.top, 44)
        .padding(.bottom, 28)
        .frame(width: 560, height: 680, alignment: .topLeading)
        .background(Ink.surface)
        .onReceive(timer) { _ in
            guard preview == nil else { return }
            let now = OnboardingState.current
            guard now.mic != live.mic || now.ax != live.ax else { return }
            let became = !live.ready && now.ready
            withAnimation(Ink.spring) { live.mic = now.mic; live.ax = now.ax }
            if became { practiceStart = Date(); practiceFocused = true }
        }
        .onAppear { practiceStart = Date() }
    }

    // MARK: - Permission rows

    private func row(_ n: Int, _ p: Permission, granted: Bool) -> some View {
        let asked = p == .accessibility && state.axAsked && !granted
        let active = !granted && (p == .microphone || state.mic)
        return VStack(alignment: .leading, spacing: 12) {
        HStack(alignment: .top, spacing: 16) {
            Text(String(format: "%02d", n))
                .font(Ink.mono(11)).foregroundStyle(Ink.tertiary)
                .frame(width: 20, alignment: .leading)
                .padding(.top, 3)
            VStack(alignment: .leading, spacing: 4) {
                Text(p.title).font(Ink.text(15, .medium)).foregroundStyle(Ink.ink)
                Text(p.why).font(Ink.text(13)).foregroundStyle(Ink.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 16)
            ZStack(alignment: .trailing) {
                Tick(on: granted).opacity(granted ? 1 : 0)
                if !granted {
                    Button(p == .microphone ? "Allow" : (asked ? "Open again" : "Open Settings")) {
                        p.request()
                        if p == .accessibility { withAnimation(Ink.spring) { live.axAsked = true } }
                    }
                    .buttonStyle(InkButtonStyle(prominent: active && !asked, compact: true))
                    .transition(.opacity)
                }
            }
            .frame(minWidth: 28, alignment: .trailing)
        }
        if asked { axHelp.padding(.leading, 36).transition(.opacity.combined(with: .move(edge: .top))) }
        }
        .padding(.vertical, 14)
        .opacity(granted || active ? 1 : 0.5)
    }

    /// The fix for the stuck system alert: plain words plus a tile you can drag into the list if it isn't there.
    private var axHelp: some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text("Turn on slopTranslate in the list.").font(Ink.text(12, .medium)).foregroundStyle(Ink.ink)
                Text("Not listed? Drag this tile in.").font(Ink.text(12)).foregroundStyle(Ink.tertiary)
            }
            .fixedSize(horizontal: false, vertical: true)
            .layoutPriority(1)
            Spacer(minLength: 8)
            AppTile()
        }
        .padding(.leading, 14).padding(.trailing, 8).padding(.vertical, 8)
        .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(Ink.wash))
    }

    // MARK: - Try it

    private var tryIt: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 16) {
                Text("03").font(Ink.mono(11)).foregroundStyle(Ink.tertiary).frame(width: 20, alignment: .leading)
                Text("Try it").font(Ink.text(15, .medium)).foregroundStyle(Ink.ink)
            }
            ZStack(alignment: .topLeading) {
                if practice.isEmpty && practiceEntry == nil {
                    HStack(spacing: 6) {
                        Text("Click here, hold").foregroundStyle(Ink.tertiary)
                        Keycap(label: keyLabel)
                        Text("and say “make the button pop”.").foregroundStyle(Ink.tertiary)
                    }
                    .font(Ink.text(13))
                    .padding(.horizontal, 14).padding(.top, 12)
                    .allowsHitTesting(false)
                }
                if let e = practiceEntry, preview != nil {
                    Text(e.output).font(Ink.mono(12)).foregroundStyle(Ink.ink).lineSpacing(3)
                        .padding(.horizontal, 14).padding(.top, 12)
                } else {
                    TextEditor(text: $practice)
                        .font(Ink.mono(12))
                        .scrollContentBackground(.hidden)
                        .padding(.horizontal, 9).padding(.top, 10)
                        .focused($practiceFocused)
                        .disabled(!state.ready)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 88, maxHeight: 88, alignment: .topLeading)
            .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(Ink.wash))
            .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous)
                .strokeBorder(practiceFocused ? Ink.ink.opacity(0.32) : Ink.hairline, lineWidth: 1))
            if let e = practiceEntry, !e.terms.isEmpty {
                HStack(spacing: 6) { ForEach(e.terms.prefix(4), id: \.self) { TermChip(term: $0) } }
            } else if let note = speechNote {
                Text(note).font(Ink.mono(11)).foregroundStyle(Ink.tertiary)
            }
        }
        .opacity(state.ready ? 1 : 0.4)
    }

    private var speechNote: String? {
        guard preview == nil else { return nil }
        return switch speech.status {
        case .downloading(let p): "downloading on-device speech model · \(Int(p * 100))%"
        case .checking: "preparing on-device speech…"
        default: nil
        }
    }
}

/// Hairline ring that fills with ink and draws its check when a permission flips on.
private struct Tick: View {
    let on: Bool
    var body: some View {
        ZStack {
            Circle().fill(on ? Ink.ink : Color.clear)
            Circle().strokeBorder(on ? Color.clear : Ink.hairline, lineWidth: 1)
            DrawnCheck(progress: on ? 1 : 0)
                .stroke(Ink.inverse, style: StrokeStyle(lineWidth: 1.8, lineCap: .round, lineJoin: .round))
                .frame(width: 11, height: 11)
        }
        .frame(width: 24, height: 24)
        .scaleEffect(on ? 1 : 0.8)
        .animation(.spring(response: 0.4, dampingFraction: 0.7).delay(0.05), value: on)
        .padding(.top, 2)
    }
}

/// The app itself as a drag source, for System Settings' Accessibility list.
private struct AppTile: View {
    var body: some View {
        HStack(spacing: 8) {
            RoundedRectangle(cornerRadius: 5, style: .continuous).fill(Ink.pillBlack)
                .overlay(SettleWave().stroke(.white, style: StrokeStyle(lineWidth: 1.2, lineCap: .round))
                    .frame(width: 13, height: 6))
                .overlay(RoundedRectangle(cornerRadius: 5, style: .continuous).strokeBorder(.white.opacity(0.12), lineWidth: 1))
                .frame(width: 20, height: 20)
            Text("slopTranslate").font(Ink.mono(11, .medium)).foregroundStyle(Ink.ink).fixedSize()
        }
        .padding(.horizontal, 10).frame(height: 32)
        .background(RoundedRectangle(cornerRadius: 8, style: .continuous).fill(Ink.raised))
        .overlay(RoundedRectangle(cornerRadius: 8, style: .continuous).strokeBorder(Ink.hairline, lineWidth: 1))
        .onDrag { NSItemProvider(object: Bundle.main.bundleURL as NSURL) }
        .help("Drag into System Settings > Privacy & Security > Accessibility")
    }
}
