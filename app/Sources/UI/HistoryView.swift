import SwiftUI

struct HistoryView: View {
    @ObservedObject private var store = HistoryStore.shared

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text("\(store.entries.count) prompts upgraded · \(store.termsLearned) terms learned").font(.headline)
                Spacer()
                Button("Clear") { store.clear() }.disabled(store.entries.isEmpty)
            }
            .padding(12)
            Divider()
            if store.entries.isEmpty {
                ContentUnavailableView("No prompts yet", systemImage: "waveform",
                                       description: Text("Hold Fn, say what you want, let go."))
            } else {
                List(store.entries) { HistoryRow(entry: $0) }
            }
        }
    }
}

private struct HistoryRow: View {
    let entry: HistoryEntry

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 6) {
                Text(entry.date, style: .relative).foregroundStyle(.secondary)
                Text("·").foregroundStyle(.tertiary)
                Text([entry.app, entry.mode, entry.domains.joined(separator: ", ")].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: " · "))
                    .foregroundStyle(.secondary)
                if entry.fellBack { Text("fallback").foregroundStyle(.orange) }
                Spacer()
                Text("\(entry.latencyMs) ms").monospacedDigit().foregroundStyle(.tertiary)
            }
            .font(.caption)
            block("Said", entry.said, dim: true)
            block("Prompt", entry.output, dim: false)
            if !entry.terms.isEmpty {
                Text(entry.terms.map { "+ \($0)" }.joined(separator: "   ")).font(.caption.weight(.medium))
            }
        }
        .padding(.vertical, 6)
    }

    private func block(_ title: String, _ text: String, dim: Bool) -> some View {
        HStack(alignment: .top) {
            Text(text).textSelection(.enabled).foregroundStyle(dim ? .secondary : .primary).frame(maxWidth: .infinity, alignment: .leading)
            Button { copy(text) } label: { Image(systemName: "doc.on.doc") }
                .buttonStyle(.borderless).help("Copy \(title.lowercased())")
        }
    }

    private func copy(_ s: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(s, forType: .string)
    }
}
