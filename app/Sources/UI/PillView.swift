import SwiftUI

/// The Ink pill. Always black, white ink, one hairline. Recording grows from a capsule into a card as words come in;
/// on release the card holds the transcript and each word dissolves as a prompt word types in (the one big moment);
/// then it springs back to a capsule with "+ term" chips and fades away.
struct PillView: View {
    @ObservedObject var model: PillModel
    /// Fixed clock for offscreen previews; nil = live (TimelineView).
    var frozen: Date? = nil
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    static let maxText: CGFloat = 528          // 560 card - 2 x 16 padding
    static let lineH: CGFloat = 20
    static let liveSize: CGFloat = 14          // SF Pro Text, live words + held transcript
    static let promptSize: CGFloat = 12        // SF Mono, the prompt
    static let radius: CGFloat = 19

    var body: some View {
        VStack(spacing: 0) {
            Spacer(minLength: 0)
            if model.phase != .hidden {
                card
                    .transition(reduceMotion ? .opacity
                                : .scale(scale: 0.94, anchor: .bottom).combined(with: .opacity))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
        .padding(.bottom, 20)
        .environment(\.colorScheme, .dark)
    }

    private var needsClock: Bool { [.recording, .processing, .streaming].contains(model.phase) }

    private var card: some View {
        clocked { now in content(now) }
            .background(RoundedRectangle(cornerRadius: Self.radius, style: .continuous).fill(Ink.pillBlack))
            .overlay(RoundedRectangle(cornerRadius: Self.radius, style: .continuous)
                .strokeBorder(Color.white.opacity(0.12), lineWidth: 1))
            .compositingGroup()
            .shadow(color: .black.opacity(0.30), radius: 18, y: 8)
            .shadow(color: .black.opacity(0.22), radius: 2, y: 1)
            .animation(reduceMotion ? .easeInOut(duration: 0.2) : Ink.spring, value: model.phase)
    }

    @ViewBuilder private func clocked<V: View>(@ViewBuilder _ f: @escaping (Date) -> V) -> some View {
        if let frozen { f(frozen) }
        else { TimelineView(.animation(paused: !needsClock)) { f($0.date) } }
    }

    // MARK: - Phases

    @ViewBuilder private func content(_ now: Date) -> some View {
        switch model.phase {
        case .hidden:
            EmptyView()
        case .recording:
            VStack(alignment: .leading, spacing: 0) {
                header(now, live: true)
                if !model.liveWords.isEmpty {
                    liveWords.padding(.bottom, 12).transition(.opacity)
                }
            }
            .padding(.horizontal, 16)
            .frame(width: recordingWidth + 32)
            .animation(reduceMotion ? nil : Ink.spring, value: model.liveWords.count)
        case .processing, .streaming:
            VStack(alignment: .leading, spacing: 0) {
                header(now, live: false)
                morph(now).padding(.bottom, 12)
            }
            .padding(.horizontal, 16)
            .frame(width: Self.maxText + 32)
        case .done:
            done.padding(.horizontal, 14).frame(height: 38).transition(.opacity)
        case .message:
            message.padding(.horizontal, 16).frame(height: 38).transition(.opacity)
        }
    }

    /// 188 + 32 = the 220 pt capsule; grows with the live words up to the 560 pt card.
    private var recordingWidth: CGFloat {
        guard !model.liveWords.isEmpty else { return 188 }
        return max(188, WordLayout.layout(model.liveWords, mono: false, size: Self.liveSize, width: Self.maxText).width)
    }

    /// Dot, waveform (mirrored from the center), and a mode tag once the words are captured.
    private func header(_ now: Date, live: Bool) -> some View {
        HStack(spacing: 0) {
            PulseDot(now: now, live: live)
            Spacer(minLength: 14)
            Waveform(levels: model.levels, settled: !live, shimmer: !live && model.phase == .processing, now: now)
            Spacer(minLength: 14)
            if live { Color.clear.frame(width: 6, height: 6) }
            else { MonoTag(text: model.modeLabel, ink: .white).transition(.opacity) }
        }
        .frame(height: 38)
        .frame(minWidth: 188)
    }

    // MARK: - Live words (recording)

    private var liveWords: some View {
        let words = model.liveWords
        let lay = WordLayout.layout(words, mono: false, size: Self.liveSize, width: Self.maxText)
        let visibleLines = min(lay.lines, 2)
        let firstLine = lay.lines - visibleLines
        return ZStack(alignment: .topLeading) {
            ForEach(lay.items.filter { $0.line >= firstLine - 1 }, id: \.index) { it in
                Text(words[it.index])
                    .font(Ink.text(Self.liveSize))
                    .foregroundStyle(.white.opacity(0.92))
                    .fixedSize()
                    .offset(x: it.x, y: CGFloat(it.line - firstLine) * Self.lineH)
                    .transition(.opacity)
            }
        }
        .frame(width: max(lay.width, 1), height: CGFloat(visibleLines) * Self.lineH, alignment: .topLeading)
        .clipped()
        .mask(EdgeFade(active: lay.lines > 2, lineH: Self.lineH))
        .animation(.easeOut(duration: 0.18), value: words)
    }

    // MARK: - The morph

    private func morph(_ now: Date) -> some View {
        let t = model.transcript, p = model.prompt
        let tl = WordLayout.layout(t.map(\.text), mono: false, size: Self.liveSize, width: Self.maxText)
        let pl = WordLayout.layout(p.map(\.text), mono: true, size: Self.promptSize, width: Self.maxText)

        // How many prompt lines have started, as a continuous value (line L grows in with its first word).
        var promptLines: CGFloat = 0
        // A line starts to open 60 ms before its first word and is fully open 160 ms later, so the scroll
        // follows the words that have actually appeared (also when the end of the morph is compressed).
        let leadTime = 0.06
        if let newest = pl.items.last(where: {
            !p[$0.index].isBreak && (p[$0.index].at.map { $0.addingTimeInterval(-leadTime) <= now } ?? false) }) {
            let first = pl.items.first { $0.line == newest.line && !p[$0.index].isBreak } ?? newest
            let opened = p[first.index].at.map { now.timeIntervalSince($0.addingTimeInterval(-leadTime)) / 0.16 } ?? 0
            promptLines = CGFloat(newest.line) + ease(CGFloat(min(max(opened, 0), 1)))
        }
        let tScroll = CGFloat(max(0, tl.lines - 4))
        let transcriptGone = t.allSatisfy { progress($0.at, now) >= 1 }
        let tLinesShown = transcriptGone ? 0 : CGFloat(min(tl.lines, 4))
        let windowLines = max(1, min(4, max(tLinesShown, promptLines)))
        let pScroll = max(0, promptLines - 4)
        let firstPromptLine = Int(pScroll.rounded(.down))

        return ZStack(alignment: .topLeading) {
            ForEach(tl.items.filter { CGFloat($0.line) >= tScroll && progress(t[$0.index].at, now) < 1 }, id: \.index) { it in
                let e = ease(progress(t[it.index].at, now))
                Text(t[it.index].text)
                    .font(Ink.text(Self.liveSize))
                    .foregroundStyle(.white.opacity(0.64 * (1 - e)))
                    .fixedSize()
                    .blur(radius: reduceMotion ? 0 : 6 * e)
                    .offset(x: it.x, y: (CGFloat(it.line) - tScroll) * Self.lineH + (reduceMotion ? 0 : -3 * e))
            }
            ForEach(pl.items.filter { $0.line >= firstPromptLine && !p[$0.index].isBreak
                                        && (p[$0.index].at.map { $0 <= now } ?? false) }, id: \.index) { it in
                let e = ease(progress(p[it.index].at, now))
                Text(p[it.index].text)
                    .font(Ink.mono(Self.promptSize))
                    .foregroundStyle(.white.opacity(e))
                    .fixedSize()
                    .blur(radius: reduceMotion ? 0 : 6 * (1 - e))
                    .offset(x: it.x, y: (CGFloat(it.line) - pScroll) * Self.lineH + 1.5 + (reduceMotion ? 0 : 4 * (1 - e)))
            }
        }
        .frame(width: Self.maxText, height: windowLines * Self.lineH, alignment: .topLeading)
        .clipped()
        .mask(TopFade(active: pScroll > 0.01))
    }

    private func progress(_ at: Date?, _ now: Date) -> CGFloat {
        guard let at else { return 0 }
        let d = reduceMotion ? 0.2 : PillModel.wordDuration
        return CGFloat(min(max(now.timeIntervalSince(at) / d, 0), 1))
    }

    private func ease(_ x: CGFloat) -> CGFloat { 1 - pow(1 - x, 3) }

    // MARK: - End states

    @ViewBuilder private var done: some View {
        HStack(spacing: 10) {
            DrawnCheck().stroke(.white, style: StrokeStyle(lineWidth: 1.6, lineCap: .round, lineJoin: .round))
                .frame(width: 12, height: 12)
            if model.rawMode {
                Text("Pasted as you said it").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88))
                MonoTag(text: "raw", ink: .white)
            } else if let note = model.note {
                Text(note).font(Ink.text(13)).foregroundStyle(.white.opacity(0.88)).lineLimit(1)
                MonoTag(text: "fallback", ink: .white)
            } else if model.terms.isEmpty {
                Text("Pasted").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88))
            } else {
                HStack(spacing: 6) { ForEach(fittingTerms, id: \.self) { TermChip(term: $0, ink: .white) } }
            }
        }
    }

    /// As many chips as fit in the 560 pt capsule (check + padding take ~50 pt), always at least one.
    private var fittingTerms: [String] {
        var used: CGFloat = 50, out: [String] = []
        for t in model.terms {
            let w = WordLayout.width("+ \(t)", mono: true, size: 11) + 16 + (out.isEmpty ? 0 : 6)
            if !out.isEmpty, used + w > Self.maxText + 32 { break }
            used += w; out.append(t)
        }
        return out
    }

    private var message: some View {
        HStack(spacing: 10) {
            switch model.messageKind {
            case .cancelled: Keycap(label: "esc", size: 9, ink: .white)
            case .nothingHeard: Capsule().fill(.white.opacity(0.64)).frame(width: 14, height: 1.5)
            case .warning: Circle().strokeBorder(.white.opacity(0.64), lineWidth: 1.2).frame(width: 8, height: 8)
            case .info: Circle().fill(.white.opacity(0.64)).frame(width: 5, height: 5)
            }
            Text(model.note ?? "").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88)).lineLimit(1)
        }
    }
}

// MARK: - Pieces

/// The only "color" in the app: a white dot that breathes while listening.
private struct PulseDot: View {
    let now: Date
    let live: Bool
    var body: some View {
        let t = now.timeIntervalSinceReferenceDate
        let s = live ? 0.5 + 0.5 * sin(t * 2 * .pi / 1.15) : 0
        Circle().fill(.white)
            .frame(width: 6, height: 6)
            .scaleEffect(live ? 0.82 + 0.18 * s : 0.82)
            .opacity(live ? 0.5 + 0.5 * s : 0.4)
            .background(Circle().fill(.white.opacity(live ? 0.16 * s : 0)).frame(width: 14, height: 14))
            .frame(width: 6, height: 6)
    }
}

/// 28 fine bars, mirrored from the center: the newest level sits in the middle and travels outwards.
/// `settled` flattens it into a line (the menu bar glyph's straight end); `shimmer` runs a soft light along it.
struct Waveform: View {
    let levels: [CGFloat]
    var settled = false
    var shimmer = false
    var now = Date()

    var body: some View {
        let half = levels.count
        let sweep = (now.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 1.3) / 1.3) * 1.6 - 0.3
        HStack(alignment: .center, spacing: 2.5) {
            ForEach(0..<(half * 2), id: \.self) { i in
                let d = i < half ? half - 1 - i : i - half
                let env = 1 - 0.55 * pow(CGFloat(d) / CGFloat(max(half - 1, 1)), 2)
                let h = settled ? 1.5 : 1.5 + min(levels[d], 1) * 20 * env
                let x = CGFloat(i) / CGFloat(half * 2 - 1)
                let glow = shimmer ? exp(-pow((x - sweep) / 0.12, 2)) : 0
                Capsule().fill(.white)
                    .frame(width: 1.5, height: h)
                    .opacity(settled ? 0.28 + 0.72 * glow : 0.5 + 0.5 * env)
            }
        }
        .frame(height: 24)
        .animation(settled ? Ink.spring : .linear(duration: 0.045), value: levels)
        .animation(Ink.spring, value: settled)
    }
}

/// Fades the oldest words out at the left of the first visible line.
private struct EdgeFade: View {
    let active: Bool
    let lineH: CGFloat
    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 0) {
                LinearGradient(colors: [.black.opacity(active ? 0 : 1), .black], startPoint: .leading, endPoint: .trailing)
                    .frame(width: 96)
                Color.black
            }
            .frame(height: lineH)
            Color.black
        }
    }
}

/// Fades the top line once the prompt has scrolled past four lines.
private struct TopFade: View {
    let active: Bool
    var body: some View {
        VStack(spacing: 0) {
            LinearGradient(colors: [.black.opacity(active ? 0 : 1), .black], startPoint: .top, endPoint: .bottom)
                .frame(height: 16)
            Color.black
        }
    }
}
