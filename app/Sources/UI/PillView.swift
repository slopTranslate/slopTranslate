import SwiftUI

/// Black-and-white Wispr-style pill. Hidden -> waveform + live words -> shimmer -> streaming preview -> "+terms".
struct PillView: View {
    @ObservedObject var model: PillModel

    var body: some View {
        VStack {
            Spacer(minLength: 0)
            if model.phase != .hidden {
                content
                    .padding(.horizontal, 14)
                    .padding(.vertical, 9)
                    .background(Capsule().fill(Color.black))
                    .overlay(Capsule().strokeBorder(Color.white.opacity(0.14), lineWidth: 1))
                    .shadow(color: .black.opacity(0.35), radius: 12, y: 4)
                    .transition(.scale(scale: 0.85, anchor: .bottom).combined(with: .opacity))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
        .padding(.bottom, 6)
        .environment(\.colorScheme, .dark)
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .hidden:
            EmptyView()
        case .recording:
            HStack(spacing: 10) {
                Waveform(levels: model.levels)
                if !model.partial.isEmpty { liveText(model.partial, opacity: 0.95) }
            }
        case .processing:
            Shimmer { liveText(model.partial.isEmpty ? (model.rawMode ? "pasting" : "translating") : model.partial, opacity: 0.5) }
        case .streaming:
            Text(model.preview.suffix(160))
                .font(.system(size: 12))
                .foregroundStyle(.white.opacity(0.85))
                .lineLimit(2)
                .truncationMode(.head)
                .frame(maxWidth: 460, alignment: .leading)
        case .done:
            HStack(spacing: 8) {
                Image(systemName: "checkmark").font(.system(size: 11, weight: .bold)).foregroundStyle(.white)
                if let note = model.note { label(note, opacity: 0.8) }
                ForEach(model.terms, id: \.self) { term in
                    Text("+ \(term)")
                        .font(.system(size: 12, weight: .medium))
                        .foregroundStyle(.black)
                        .padding(.horizontal, 7).padding(.vertical, 2)
                        .background(Capsule().fill(.white))
                }
            }
        case .message:
            label(model.note ?? "", opacity: 0.9)
        }
    }

    private func liveText(_ s: String, opacity: Double) -> some View {
        Text(s.count > 70 ? "…" + s.suffix(70) : s)
            .font(.system(size: 13, weight: .medium))
            .foregroundStyle(.white.opacity(opacity))
            .lineLimit(1)
            .frame(maxWidth: 420, alignment: .leading)
            .fixedSize(horizontal: true, vertical: false)
    }

    private func label(_ s: String, opacity: Double) -> some View {
        Text(s).font(.system(size: 12, weight: .medium)).foregroundStyle(.white.opacity(opacity)).lineLimit(1)
    }
}

struct Waveform: View {
    let levels: [CGFloat]
    var body: some View {
        HStack(alignment: .center, spacing: 2) {
            ForEach(levels.indices, id: \.self) { i in
                Capsule().fill(.white)
                    .frame(width: 2, height: 3 + levels[i] * 16)
            }
        }
        .frame(height: 20)
        .animation(.linear(duration: 0.05), value: levels)
    }
}

/// A soft light band sweeping across its content.
struct Shimmer<Content: View>: View {
    @ViewBuilder let content: Content
    var body: some View {
        TimelineView(.animation) { tl in
            let t = tl.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 1.4) / 1.4
            content.overlay {
                GeometryReader { geo in
                    LinearGradient(colors: [.clear, .white.opacity(0.9), .clear], startPoint: .leading, endPoint: .trailing)
                        .frame(width: geo.size.width * 0.45)
                        .offset(x: (geo.size.width * 1.45) * t - geo.size.width * 0.45)
                }
                .mask(content)
            }
        }
    }
}
