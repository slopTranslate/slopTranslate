import SwiftUI

/// Live window: binds the store to the list.
struct HistoryView: View {
    @ObservedObject private var store = HistoryStore.shared
    var body: some View {
        HistoryList(entries: store.entries, termsLearned: store.termsLearned, onClear: { store.clear() },
                    onReport: { WindowManager.main?.show(.slopReport) })
    }
}

/// Before/after log: what you said (quiet) above the prompt you got (3 lines, double-click for all), its terms, meta.
struct HistoryList: View {
    let entries: [HistoryEntry]
    let termsLearned: Int
    var onClear: () -> Void = {}
    var onReport: () -> Void = {}
    var now: Date? = nil
    var hoveredPreview: UUID? = nil
    var confirmPreview = false
    @ObservedObject private var settings = Settings.shared
    @State private var confirming = false
    private var confirmingClear: Bool {
        get { confirming || confirmPreview }
        nonmutating set { confirming = newValue }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .lastTextBaseline) {
                Text("History").inkHeading(24)
                Spacer()
                if !entries.isEmpty {
                    if confirmingClear {
                        Text("Clear all \(entries.count) prompts?").font(Ink.text(13)).foregroundStyle(Ink.secondary)
                        Button("Clear") { confirmingClear = false; onClear() }
                            .buttonStyle(.plain).font(Ink.text(13, .medium)).foregroundStyle(Ink.ink).padding(.leading, 12)
                        Button("Cancel") { withAnimation(Ink.quick) { confirmingClear = false } }
                            .buttonStyle(.plain).font(Ink.text(13)).foregroundStyle(Ink.tertiary).padding(.leading, 12)
                    } else {
                        Text("\(entries.count) prompts · \(termsLearned) terms learned")
                            .font(Ink.text(13)).foregroundStyle(Ink.tertiary)
                        Button("Clear") { withAnimation(Ink.quick) { confirmingClear = true } }
                            .buttonStyle(.plain).font(Ink.text(13)).foregroundStyle(Ink.tertiary).padding(.leading, 16)
                    }
                }
            }
            .padding(.horizontal, 32)
            .padding(.top, 48)
            .padding(.bottom, entries.isEmpty ? 20 : 14)
            if !entries.isEmpty { weekStrip.padding(.horizontal, 32).padding(.bottom, 18) }
            Rectangle().fill(Ink.hairline).frame(height: 1)

            if entries.isEmpty {
                empty
            } else {
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(entries) { e in
                            HistoryRow(entry: e, now: now ?? Date(), forceHover: hoveredPreview == e.id)
                            Rectangle().fill(Ink.hairline).frame(height: 1).padding(.horizontal, HistoryRow.edge)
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

    /// This week, quietly: prompts, slop removed, the top filler; and the way into the Slop Report.
    private var weekStrip: some View {
        let s = SlopStats.week(entries, now: now ?? Date())
        func stat(_ n: String, _ label: String) -> Text {
            Text(n).foregroundStyle(Ink.ink) + Text(" \(label)").foregroundStyle(Ink.tertiary)
        }
        var line = Text("This week").foregroundStyle(Ink.tertiary)
            + Text("   ") + stat("\(s.prompts)", s.prompts == 1 ? "prompt" : "prompts")
            + Text("   ") + stat("\(s.slopPercent)%", "slop removed")
        if let f = s.topFiller {
            line = line + Text("   ") + Text("top filler ").foregroundStyle(Ink.tertiary)
                + Text("“\(f.phrase)”").foregroundStyle(Ink.ink) + Text(" ×\(f.count)").foregroundStyle(Ink.tertiary)
        }
        return HStack(alignment: .firstTextBaseline) {
            line.font(Ink.text(13).monospacedDigit()).lineLimit(1)
            Spacer(minLength: 16)
            Button { onReport() } label: {
                Text("Slop Report").font(Ink.text(13, .medium)).foregroundStyle(Ink.ink).contentShape(Rectangle())
            }
            .buttonStyle(.plain)
        }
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
    @State private var textWidth: CGFloat = 556

    /// Dividers and the hover plate share this inset, so the highlight lines up with the hairlines.
    static let edge: CGFloat = 20
    private var showsCopy: Bool { hover || forceHover || copied }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            StruckText(said: entry.said, keep: 0.40, slop: 0.24)
                .font(Ink.text(13))
                .lineLimit(2)
                .textSelection(.enabled)
                .padding(.trailing, 64)
            Text(expanded ? entry.output : Self.clip(entry.output, lines: 3, width: textWidth))
                .font(Ink.text(13)).foregroundStyle(Ink.ink)
                .lineSpacing(4)
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
                .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { textWidth = $0 }
                .onTapGesture(count: 2) { withAnimation(Ink.quick) { expanded.toggle() } }
            if !entry.terms.isEmpty {
                HStack(spacing: 6) { ForEach(entry.terms.prefix(5), id: \.self) { TermChip(term: $0) } }
                    .padding(.top, 2)
            }
            Text(meta).font(Ink.text(13)).foregroundStyle(Ink.tertiary)
        }
        .padding(.horizontal, 32)
        .padding(.vertical, 20)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(Ink.ink.opacity(showsCopy ? 0.035 : 0))
                .padding(.horizontal, Self.edge).padding(.vertical, 4)
        )
        .overlay(alignment: .topTrailing) {
            Button { copy() } label: {
                Text(copied ? "Copied" : "Copy").font(Ink.text(13, .medium))
                    .foregroundStyle(copied ? Ink.ink : Ink.secondary)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .padding(.top, 20).padding(.trailing, 32)
            .opacity(showsCopy ? 1 : 0)
        }
        .onHover { h in withAnimation(.easeOut(duration: 0.12)) { hover = h } }
    }

    /// Collapsed prompt: paragraphs joined, cut at a word boundary to `lines` lines, trailing punctuation dropped
    /// before a single "…" (SwiftUI's own truncation gave "logic.…" when the cut fell on a line break).
    static func clip(_ text: String, lines: Int, width: CGFloat) -> String {
        let words = PillModel.words(text)
        let lay = WordLayout.layout(words, mono: false, size: 13, width: max(width, 100))
        guard lay.lines > lines else { return text }
        let ell = WordLayout.width(" …", mono: false, size: 13)
        var keep = lay.items.filter { $0.line < lines }
        // Make room for the ellipsis on the last line.
        while let last = keep.last, last.line == lines - 1,
              last.x + WordLayout.width(words[last.index], mono: false, size: 13) + ell > width {
            keep.removeLast()
        }
        var out = keep.map { words[$0.index] }.joined(separator: " ")
        while let c = out.last, ".,;:—-".contains(c) { out.removeLast() }
        return out + "…"
    }

    private var meta: String {
        let f = RelativeDateTimeFormatter()
        f.unitsStyle = .short
        let when = now.timeIntervalSince(entry.date) < 45 ? "just now" : f.localizedString(for: entry.date, relativeTo: now)
        let mode = entry.mode == Mode.sharpen.rawValue ? nil : (Mode(rawValue: entry.mode).map(\.displayName) ?? (entry.mode == "raw" ? "Raw" : nil))
        let parts = [entry.app, when, entry.domains.first, mode, entry.fellBack ? "Your words, not rewritten" : nil,
                     slopPart, "\(entry.latencyMs) ms"].compactMap { $0 }.filter { !$0.isEmpty }
        return parts.joined(separator: " · ")
    }

    private var slopPart: String? {
        guard entry.mode != "raw", !entry.fellBack else { return nil }
        let s = Slop.score(entry.said).score
        return s >= 1 ? "\(s)% slop" : nil
    }

    private func copy() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(entry.output, forType: .string)
        withAnimation(.easeOut(duration: 0.12)) { copied = true }
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { withAnimation { copied = false } }
    }
}
