import SwiftUI

/// Live window: binds the store to the list.
struct HistoryView: View {
    @ObservedObject private var store = HistoryStore.shared
    var body: some View {
        HistoryList(entries: store.entries, termsLearned: store.termsLearned, onClear: { store.clear() })
    }
}

/// Before/after log: what you said (quiet) above the prompt you got (mono), its terms, app and time.
struct HistoryList: View {
    let entries: [HistoryEntry]
    let termsLearned: Int
    var onClear: () -> Void = {}
    var now: Date? = nil
    var hoveredPreview: UUID? = nil
    @ObservedObject private var settings = Settings.shared

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .lastTextBaseline) {
                Text("History").inkHeading(24)
                Spacer()
                if !entries.isEmpty {
                    Text("\(entries.count) prompts · \(termsLearned) terms learned")
                        .font(Ink.mono(11)).foregroundStyle(Ink.tertiary)
                    Button("Clear", action: onClear)
                        .buttonStyle(InkButtonStyle(prominent: false, compact: true))
                        .padding(.leading, 8)
                }
            }
            .padding(.horizontal, 32)
            .padding(.top, 48)
            .padding(.bottom, 20)
            Rectangle().fill(Ink.hairline).frame(height: 1)

            if entries.isEmpty {
                empty
            } else {
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(entries) { e in
                            HistoryRow(entry: e, now: now ?? Date(), forceHover: hoveredPreview == e.id)
                            Rectangle().fill(Ink.hairline).frame(height: 1).padding(.horizontal, 32)
                        }
                    }
                }
                .scrollIndicators(.automatic)
            }
        }
        .frame(minWidth: 520, idealWidth: 620, maxWidth: .infinity, minHeight: 420, idealHeight: 640, maxHeight: .infinity,
               alignment: .topLeading)
        .background(Ink.surface)
    }

    private var empty: some View {
        VStack(spacing: 0) {
            Spacer()
            SettleWave().stroke(Ink.ink.opacity(0.4), style: StrokeStyle(lineWidth: 1.6, lineCap: .round, lineJoin: .round))
                .frame(width: 64, height: 20)
                .padding(.bottom, 24)
            HStack(spacing: 8) {
                Text("Hold").foregroundStyle(Ink.ink)
                Keycap(label: settings.hotkey == .fn ? "fn" : "⌥", size: 13)
                Text("and say something sloppy.").foregroundStyle(Ink.ink)
            }
            .font(Ink.text(17, .medium))
            Text("Every prompt lands here, with what you said above it\nand the expert terms it added.")
                .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                .multilineTextAlignment(.center).lineSpacing(3)
                .padding(.top, 12)
            Spacer()
            Spacer()
        }
        .frame(maxWidth: .infinity)
    }
}

private struct HistoryRow: View {
    let entry: HistoryEntry
    let now: Date
    var forceHover = false
    @State private var hover = false
    @State private var copied = false
    @State private var expanded = false

    private var showsCopy: Bool { hover || forceHover || copied }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(entry.said)
                .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                .lineLimit(2)
                .textSelection(.enabled)
                .padding(.trailing, 120)
            Text(entry.output)
                .font(Ink.mono(12)).foregroundStyle(Ink.ink)
                .lineSpacing(4)
                .lineLimit(expanded ? nil : 6)
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
                .onTapGesture(count: 2) { withAnimation(Ink.quick) { expanded.toggle() } }
            if !entry.terms.isEmpty {
                HStack(spacing: 6) { ForEach(entry.terms.prefix(5), id: \.self) { TermChip(term: $0) } }
                    .padding(.top, 2)
            }
            HStack(spacing: 8) {
                Text(meta).font(Ink.mono(11)).foregroundStyle(Ink.tertiary)
                if entry.fellBack { MonoTag(text: "fallback") }
                if entry.mode == "raw" { MonoTag(text: "raw") }
            }
        }
        .padding(.horizontal, 32)
        .padding(.vertical, 20)
        .background(Ink.ink.opacity(showsCopy ? 0.025 : 0))
        .overlay(alignment: .topTrailing) {
            Button { copy() } label: {
                HStack(spacing: 6) {
                    Text(copied ? "Copied" : "Copy").font(Ink.text(12, .medium))
                    if !copied { Text("prompt").font(Ink.text(12)).foregroundStyle(Ink.tertiary) }
                }
                .foregroundStyle(Ink.ink)
                .padding(.horizontal, 10).frame(height: 26)
                .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(Ink.raised))
                .overlay(RoundedRectangle(cornerRadius: 7, style: .continuous).strokeBorder(Ink.hairline, lineWidth: 1))
            }
            .buttonStyle(.plain)
            .padding(.top, 17).padding(.trailing, 32)
            .opacity(showsCopy ? 1 : 0)
        }
        .onHover { h in withAnimation(.easeOut(duration: 0.12)) { hover = h } }
    }

    private var meta: String {
        let f = RelativeDateTimeFormatter()
        f.unitsStyle = .short
        let when = now.timeIntervalSince(entry.date) < 45 ? "just now" : f.localizedString(for: entry.date, relativeTo: now)
        let parts = [entry.app, when, entry.domains.first, "\(entry.latencyMs) ms"].compactMap { $0 }.filter { !$0.isEmpty }
        return parts.joined(separator: " · ")
    }

    private func copy() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(entry.output, forType: .string)
        withAnimation(.easeOut(duration: 0.12)) { copied = true }
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { withAnimation { copied = false } }
    }
}
