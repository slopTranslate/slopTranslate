import Combine
import SwiftUI

/// One screen: two permission buttons with live ticks, then a practice run into a box on this same window.
struct OnboardingView: View {
    let onDone: () -> Void
    @ObservedObject private var settings = Settings.shared
    @ObservedObject private var speech = SpeechService.shared
    @ObservedObject private var history = HistoryStore.shared
    @State private var tick = 0
    @State private var practice = ""
    @State private var practiceStart = Date()
    @FocusState private var practiceFocused: Bool
    private let timer = Timer.publish(every: 0.5, on: .main, in: .common).autoconnect()

    private var ready: Bool { _ = tick; return Permission.allRequiredGranted }
    private var practiceEntry: HistoryEntry? { history.entries.first { $0.date > practiceStart } }

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            VStack(alignment: .leading, spacing: 4) {
                Text("Hold a key. Say it sloppy. Get an expert prompt.").font(.title2.weight(.semibold))
                Text("Two permissions, then a five-second try.").foregroundStyle(.secondary)
            }
            VStack(spacing: 12) {
                ForEach(Permission.allCases) { p in permissionRow(p) }
            }
            .id(tick)
            Divider()
            VStack(alignment: .leading, spacing: 8) {
                Text("Try it").font(.headline)
                Text("Click the box, hold \(settings.hotkey == .fn ? "Fn" : "Right Option") and say: “make the button pop”. Let go.")
                    .foregroundStyle(.secondary)
                TextEditor(text: $practice)
                    .font(.system(size: 13))
                    .frame(height: 90)
                    .focused($practiceFocused)
                    .overlay(RoundedRectangle(cornerRadius: 6).strokeBorder(.quaternary))
                    .disabled(!ready)
                if let e = practiceEntry, !e.terms.isEmpty {
                    Text(e.terms.map { "+ \($0)" }.joined(separator: "   ")).font(.caption.weight(.medium))
                }
                if let note = speechNote { Text(note).font(.caption).foregroundStyle(.secondary) }
            }
            .opacity(ready ? 1 : 0.4)
            Spacer(minLength: 0)
            HStack {
                Text(KeyStore.load() == nil ? "No API key yet: add one in Settings to get rewrites." : "")
                    .font(.caption).foregroundStyle(.secondary)
                Spacer()
                Button(practiceEntry == nil ? "Skip" : "Done") { settings.onboarded = true; onDone() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!ready)
            }
        }
        .padding(24)
        .onReceive(timer) { _ in
            let was = ready
            tick += 1
            if !was, ready { practiceStart = Date(); practiceFocused = true }
        }
        .onAppear { practiceStart = Date() }
    }

    private var speechNote: String? {
        switch speech.status {
        case .downloading(let p): "Downloading the on-device speech model… \(Int(p * 100))%"
        case .checking: "Preparing on-device speech…"
        default: nil
        }
    }

    private func permissionRow(_ p: Permission) -> some View {
        HStack(spacing: 12) {
            Image(systemName: p.granted ? "checkmark.circle.fill" : "circle")
                .font(.title2).foregroundStyle(p.granted ? Color.primary : Color.secondary)
            VStack(alignment: .leading, spacing: 2) {
                Text(p.title).font(.body.weight(.medium))
                Text(p.why).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            if p.granted { Text("Allowed").font(.caption).foregroundStyle(.secondary) }
            else { Button("Allow \(p.title)") { p.request() } }
        }
    }
}
