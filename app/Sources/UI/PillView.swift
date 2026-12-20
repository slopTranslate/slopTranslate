import SwiftUI

/// The Ink pill. Always black, white ink, one hairline.
/// Recording is a 148 x 32 capsule with a centered waveform. The first live word locks it into a 440 pt card with a
/// 32 pt text inset that never moves again. On release the card takes its final 3-line height at once; the waveform
/// settles into a shimmering hairline. Then the prompt types in at the top, line by line, and pushes your words
/// down and out (the signature moment: two texts never share a line, every frame has legible text). If the prompt
/// is longer than the window, the last line freezes under a bottom fade. Then one calm "✓ Pasted · terms" line.
struct PillView: View {
    @ObservedObject var model: PillModel
    /// Fixed clock for offscreen previews and the onboarding loop; nil = live (TimelineView).
    var frozen: Date? = nil
    /// The onboarding loop labels its mode even for the default.
    var alwaysShowMode = false
    /// Previews force Reduce Motion on (the environment value is read-only).
    var forceReduceMotion = false
    @Environment(\.accessibilityReduceMotion) private var systemReduceMotion
    private var reduceMotion: Bool { forceReduceMotion || systemReduceMotion }

    /// Done-state style. false = one line "✓ Pasted · coyote time, jump buffering +2" (the calmer, default);
    /// true = chips on a 10% fill without outlines. Previews render both.
    static var doneChips = false

    static let cardWidth: CGFloat = 440
    static let inset: CGFloat = 32
    static let textWidth = PillModel.textWidth
    static let lineH: CGFloat = 18
    static let headerH: CGFloat = 32
    static let liveSize: CGFloat = 13          // SF Pro Text: live words + held transcript
    static let radius: CGFloat = 16
    static let fadeH: CGFloat = 10             // top-edge fade when older lines scroll away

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
        case .recording where model.liveWords.isEmpty:
            Waveform(levels: model.levels, now: now)
                .frame(width: 148, height: Self.headerH)
        case .recording:
            VStack(spacing: 0) {
                Waveform(levels: model.levels, now: now).frame(height: Self.headerH)
                liveWords.padding(.bottom, 14).transition(.opacity)
            }
            .frame(width: Self.cardWidth)
            .animation(reduceMotion ? nil : Ink.spring, value: model.liveWords.count)
        case .processing, .streaming:
            VStack(spacing: 0) {
                header(now)
                morph(now).padding(.bottom, 14)
            }
            .frame(width: Self.cardWidth)
        case .done:
            done.padding(.horizontal, 16).frame(height: Self.headerH).transition(.opacity)
        case .message:
            message.padding(.horizontal, 16).frame(height: Self.headerH).transition(.opacity)
        case .hint:
            hint.padding(.horizontal, 18).frame(height: Self.headerH).transition(.opacity)
        }
    }

    /// Release: the waveform settles into one hairline with a light sweep. The mode shows only when it isn't the
    /// default, as plain 11 pt at 40%.
    private func header(_ now: Date) -> some View {
        // Shimmer while nothing has typed in yet (processing, and the lead-in before the first prompt word).
        let thinking = model.phase == .processing || (model.prompt.first?.at.map { $0 > now } ?? true)
        return Waveform(levels: model.levels, settled: true, shimmer: thinking, now: now)
            .frame(maxWidth: .infinity)
            .frame(height: Self.headerH)
            .overlay(alignment: .leading) {
                if let drip = model.drip, drip.ticked(now) > 0 {
                    Text("−\(drip.ticked(now)) slop")
                        .font(Ink.text(11).monospacedDigit())
                        .foregroundStyle(.white.opacity(now < drip.end ? 0.72 : 0.40))
                        .padding(.leading, 20)
                        .animation(.easeOut(duration: 0.3), value: now < drip.end)
                }
            }
            .overlay(alignment: .trailing) {
                if let label = modeLabel {
                    Text(label).font(Ink.text(11)).foregroundStyle(.white.opacity(0.40))
                        .padding(.trailing, 20).transition(.opacity)
                }
            }
    }

    private var modeLabel: String? {
        if model.rawMode { return "Raw" }
        return model.mode != .sharpen || alwaysShowMode ? model.mode.displayName : nil
    }

    // MARK: - Live words (recording)

    /// The last two lines; older lines scroll up under a 10 pt top-edge fade (never clipped at the left).
    private var liveWords: some View {
        let words = model.liveWords
        let lay = WordLayout.layout(words, mono: false, size: Self.liveSize, width: Self.textWidth)
        let visibleLines = min(lay.lines, 2)
        let firstLine = lay.lines - visibleLines
        let peek: CGFloat = lay.lines > 2 ? Self.fadeH : 0
        return ZStack(alignment: .topLeading) {
            ForEach(lay.items.filter { $0.line >= firstLine - 1 }, id: \.index) { it in
                Text(words[it.index])
                    .font(Ink.text(Self.liveSize))
                    .foregroundStyle(.white.opacity(0.92))
                    .fixedSize()
                    .offset(x: it.x, y: peek + CGFloat(it.line - firstLine) * Self.lineH)
                    .transition(.opacity)
            }
        }
        .frame(width: Self.textWidth, height: peek + CGFloat(visibleLines) * Self.lineH, alignment: .topLeading)
        .clipped()
        .mask(EdgeFade(top: peek))
        .animation(.easeOut(duration: 0.18), value: words)
    }

    // MARK: - The morph

    private func morph(_ now: Date) -> some View {
        let t = model.transcript, p = model.prompt
        let lines = CGFloat(PillModel.windowLines)
        let tl = WordLayout.layout(t, mono: false, size: Self.liveSize, width: Self.textWidth)
        let pl = PillModel.promptLayout(p.map(\.text))
        let mono = PillModel.promptMono

        // Prompt lines opened so far, as a continuous value: a line opens over 0.16 s, starting 0.12 s before its
        // first word (the model schedules that beat), so your words slide down before the new line types in.
        var promptLines: CGFloat = 0
        let lead = 0.12, open = 0.16
        if let newest = pl.items.last(where: {
            !p[$0.index].isBreak && (p[$0.index].at.map { $0.addingTimeInterval(-lead) <= now } ?? false) }) {
            let first = pl.items.first { $0.line == newest.line && !p[$0.index].isBreak } ?? newest
            let opened = p[first.index].at.map { now.timeIntervalSince($0.addingTimeInterval(-lead)) / open } ?? 0
            promptLines = CGFloat(newest.line) + ease(CGFloat(min(max(opened, 0), 1)))
        }
        let fadeOut = clamp(model.transcriptFadeAt.map { now.timeIntervalSince($0) / PillModel.transcriptFade } ?? 0)
        // Your words recede from 64% to 40% as the first prompt line opens.
        let tBase = 0.64 - 0.24 * min(promptLines, 1)

        // Freeze: once the last visible word has landed and the prompt runs past the window, fade the bottom.
        let lastLanded = p.last(where: { !$0.isBreak }).map { progress($0.at, now) } ?? 0
        let freeze = model.promptOverflows ? ease(clamp((lastLanded - 0.5) * 2)) : 0

        return ZStack(alignment: .topLeading) {
            ForEach(heldWords(now, full: tl), id: \.id) { w in
                let pos = w.line + promptLines
                let o = clamp(lines - pos) * (1 - fadeOut) * w.alpha
                if o > 0.01, pos > -1 {
                    Text(t[w.index])
                        .font(Ink.text(Self.liveSize))
                        .foregroundStyle(.white.opacity(tBase * o))
                        .fixedSize()
                        .overlay(alignment: .leading) {
                            if w.strike > 0 {
                                Rectangle().fill(.white.opacity(0.86 * w.alpha))
                                    .frame(width: w.strikeWidth * w.strike, height: 1.2)
                                    .offset(y: 0.5)
                            }
                        }
                        .scaleEffect(x: 1 - 0.1 * w.fall, y: 1 + 0.35 * w.fall, anchor: .top)
                        .blur(radius: reduceMotion ? 0 : min(3, 2 * (1 - clamp(lines - pos)) + 1.5 * w.fall))
                        .offset(x: w.x, y: pos * Self.lineH + 8 * w.fall * w.fall)
                }
            }
            ForEach(pl.items.filter { !p[$0.index].isBreak && (p[$0.index].at.map { $0 <= now } ?? false) },
                    id: \.index) { it in
                let e = ease(progress(p[it.index].at, now))
                Text(p[it.index].text)
                    .font(mono ? Ink.mono(PillModel.promptSize) : Ink.text(PillModel.promptSize, .medium))
                    .foregroundStyle(.white.opacity(0.94 * e))
                    .fixedSize()
                    .blur(radius: reduceMotion ? 0 : 3 * (1 - e))
                    .offset(x: it.x, y: CGFloat(it.line) * Self.lineH + (mono ? 1.5 : 1) + (reduceMotion ? 0 : 3 * (1 - e)))
            }
        }
        .frame(width: Self.textWidth, height: lines * Self.lineH, alignment: .topLeading)
        .clipped()
        .mask(BottomFade(amount: freeze))
    }

    /// One held word on screen: where it sits (in lines, before the prompt pushes it), how far its strike and
    /// fall have run, and an extra alpha (the drip fade, or a Reduce Motion crossfade).
    private struct Held { let id: Int; let index: Int; let x: CGFloat; let line: CGFloat
        var alpha: CGFloat = 1; var strike: CGFloat = 0; var fall: CGFloat = 0; var strikeWidth: CGFloat = 0 }

    /// The slop drip: slop words are struck, then fall, stretch and fade, staggered; then the words that stay slide
    /// from the full layout into the compact one (Reduce Motion: slop fades, the rest crossfades into place).
    private func heldWords(_ now: Date, full: WordLayout.Result) -> [Held] {
        let t = model.transcript, window = PillModel.windowLines
        let fullScroll = max(0, full.lines - window)
        guard let drip = model.drip, model.dripKinds.count == t.count else {
            return full.items.filter { $0.line >= fullScroll }
                .map { Held(id: $0.index, index: $0.index, x: $0.x, line: CGFloat($0.line - fullScroll)) }
        }
        // Gaps close within each line only: kept words slide left, packed in order, so no two words ever cross.
        // A line left empty collapses and the lines below move up. No reflow across lines.
        let kept = t.indices.filter { model.dripKinds[$0] == nil }
        let space = WordLayout.width(" ", mono: false, size: Self.liveSize)
        var packedX: [Int: CGFloat] = [:], lineOf: [Int: Int] = [:], cursor: [Int: CGFloat] = [:]
        let keptLines = Array(Set(kept.map { full.items[$0].line })).sorted()
        for i in kept {
            let l = full.items[i].line
            packedX[i] = cursor[l, default: 0]
            cursor[l] = cursor[l, default: 0] + WordLayout.width(t[i], mono: false, size: Self.liveSize) + space
            lineOf[i] = keptLines.firstIndex(of: l) ?? 0
        }
        let compactScroll = max(0, keptLines.count - window)
        let raw = clamp(now.timeIntervalSince(drip.closeAt) / Drip.close)
        let c = raw * raw * (3 - 2 * raw)  // smoothstep
        var out: [Held] = []
        for i in kept {
            let a = full.items[i]
            let la = CGFloat(a.line - fullScroll), lb = CGFloat((lineOf[i] ?? 0) - compactScroll)
            let bx = packedX[i] ?? a.x
            if reduceMotion {
                if c < 1 { out.append(Held(id: i, index: i, x: a.x, line: la, alpha: 1 - c)) }
                if c > 0 { out.append(Held(id: 10_000 + i, index: i, x: bx, line: lb, alpha: c)) }
            } else {
                out.append(Held(id: i, index: i, x: a.x + (bx - a.x) * c, line: la + (lb - la) * c))
            }
        }
        var k = 0
        for i in t.indices where model.dripKinds[i] != nil {
            defer { k += 1 }
            let a = full.items[i]
            let s = clamp(now.timeIntervalSince(drip.strikeAt(k)) / Drip.strike)
            let f = clamp(now.timeIntervalSince(drip.fallAt(k)) / Drip.fall)
            guard f < 1 else { continue }
            var h = Held(id: 20_000 + i, index: i, x: a.x, line: CGFloat(a.line - fullScroll))
            if reduceMotion {
                h.alpha = 1 - clamp(now.timeIntervalSince(drip.strikeAt(k)) / (Drip.strike + Drip.fall))
            } else {
                h.strike = ease(s); h.fall = f; h.alpha = (1 - 0.3 * s) * (1 - f * f)
                h.strikeWidth = WordLayout.width(t[i], mono: false, size: Self.liveSize)
            }
            out.append(h)
        }
        return out
    }

    private func progress(_ at: Date?, _ now: Date) -> CGFloat {
        guard let at else { return 0 }
        let d = reduceMotion ? 0.2 : PillModel.wordDuration
        return clamp(now.timeIntervalSince(at) / d)
    }

    private func clamp(_ x: Double) -> CGFloat { CGFloat(min(max(x, 0), 1)) }
    private func clamp(_ x: CGFloat) -> CGFloat { min(max(x, 0), 1) }
    private func ease(_ x: CGFloat) -> CGFloat { 1 - pow(1 - x, 3) }

    // MARK: - End states

    private var check: some View {
        DrawnCheck().stroke(.white, style: StrokeStyle(lineWidth: 1.6, lineCap: .round, lineJoin: .round))
            .frame(width: 12, height: 12)
    }

    @ViewBuilder private var done: some View {
        HStack(spacing: 10) {
            if let note = model.note, !model.rawMode {
                // Fallback: your words went in, the rewrite didn't. Not a success, so no check.
                Text("—").font(Ink.text(13)).foregroundStyle(.white.opacity(0.64))
                Text(note.lowercased().hasPrefix("offline") ? "Pasted your words. You're offline."
                     : "Pasted your words. Rewrite unavailable.")
                    .font(Ink.text(13)).foregroundStyle(.white.opacity(0.88)).lineLimit(1)
            } else if model.rawMode {
                check
                Text("Pasted as you said it").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88))
            } else if model.asSaid {
                // Nothing to translate ("1, 2, 3", "yes", a name): no rewrite, no slop score, no terms.
                check
                Text("Pasted as said").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88))
            } else if model.firstUnslop {
                check
                (Text("First unslop").foregroundStyle(.white.opacity(0.92))
                 + Text(model.terms.isEmpty ? "" : "  ·  \(model.terms.count) new term\(model.terms.count == 1 ? "" : "s")")
                    .foregroundStyle(.white.opacity(0.64)))
                    .font(Ink.text(13))
            } else if let egg = model.egg {
                check
                (Text(egg.line).foregroundStyle(.white.opacity(0.92))
                 + Text(egg.detail.map { "  ·  \($0)" } ?? "").foregroundStyle(.white.opacity(0.64)))
                    .font(Ink.text(13, egg.detail == nil ? .regular : .medium)).lineLimit(1).fixedSize()
            } else if model.terms.isEmpty {
                check
                Text("Pasted").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88))
                slopTag
            } else if Self.doneChips {
                check
                HStack(spacing: 6) {
                    ForEach(fittingTerms(chips: true).shown, id: \.self) { TermChip(term: $0, ink: .white, fill: 0.10) }
                }
                slopTag
            } else {
                check
                let fit = fittingTerms(chips: false)
                (Text("Pasted").foregroundStyle(.white.opacity(0.92))
                 + Text("  ·  ").foregroundStyle(.white.opacity(0.40))
                 + Text(fit.shown.joined(separator: ", ")).foregroundStyle(.white.opacity(0.64))
                 + Text(fit.more > 0 ? "  +\(fit.more)" : "").foregroundStyle(.white.opacity(0.40)))
                    .font(Ink.text(13)).lineLimit(1).fixedSize()
                slopTag
            }
        }
    }

    /// The quiet score at the end of the done line ("62% slop"); hidden for clean speech and for Raw.
    static let slopTagWidth: CGFloat = 76
    private var showsSlop: Bool { !model.rawMode && model.slop.score >= 1 }
    @ViewBuilder private var slopTag: some View {
        if showsSlop {
            Text("\(model.slop.score)% slop").font(Ink.text(13).monospacedDigit())
                .foregroundStyle(.white.opacity(0.40)).fixedSize().padding(.leading, 6)
        }
    }

    /// As many terms as fit in the 440 pt capsule, always at least one; the rest become "+N".
    private func fittingTerms(chips: Bool) -> (shown: [String], more: Int) {
        let budget = Self.cardWidth - 32 - 22 - (chips ? 0 : 110) - (showsSlop ? Self.slopTagWidth : 0)
        var used: CGFloat = 0, out: [String] = []
        for t in model.terms {
            let w = chips ? WordLayout.width("+ \(t)", mono: false, size: 13) + 18 + 6
                          : WordLayout.width("\(t), ", mono: false, size: 13)
            // The one-line style names at most two terms ("coyote time, jump buffering +2"): calm, scannable.
            if !out.isEmpty, used + w > budget || (!chips && out.count == 2) { break }
            used += w; out.append(t)
        }
        return (out, model.terms.count - out.count)
    }

    @ViewBuilder private var message: some View {
        HStack(spacing: 10) {
            switch model.messageKind {
            case .cancelled: Keycap(label: "esc", size: 10, ink: .white)
            case .nothingHeard: Capsule().fill(.white.opacity(0.64)).frame(width: 14, height: 1.5)
            case .warning: Circle().strokeBorder(.white.opacity(0.64), lineWidth: 1.2).frame(width: 8, height: 8)
            case .info: Circle().fill(.white.opacity(0.64)).frame(width: 5, height: 5)
            case .copied: EmptyView()
            }
            if model.messageKind == .copied {
                HStack(spacing: 6) {
                    Text("Copied. Press").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88))
                    Keycap(label: "⌘", size: 10, ink: .white)
                    Keycap(label: "V", size: 10, ink: .white)
                }
            } else {
                Text(model.note ?? "").font(Ink.text(13)).foregroundStyle(.white.opacity(0.88)).lineLimit(1)
            }
        }
    }

    private var hint: some View {
        HStack(spacing: 7) {
            Text("Hold").foregroundStyle(.white.opacity(0.92))
            Keycap(label: Settings.shared.hotkey == .fn ? "fn" : "right ⌥", size: 10, ink: .white)
            Text("in any app and say what you want").foregroundStyle(.white.opacity(0.92))
        }
        .font(Ink.text(13))
        .fixedSize()
    }
}

// MARK: - Pieces

/// 28 fine bars, mirrored from the center: the newest level sits in the middle and travels outwards.
/// `settled` flattens it into one continuous hairline (the menu bar glyph's straight end); `shimmer` runs a soft
/// light along it while the model thinks.
struct Waveform: View {
    let levels: [CGFloat]
    var settled = false
    var shimmer = false
    var now = Date()

    static let width: CGFloat = 28 * 1.5 + 27 * 2.5

    var body: some View {
        let half = levels.count
        let sweep = (now.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 1.4) / 1.4) * 1.5 - 0.25
        ZStack {
            HStack(alignment: .center, spacing: 2.5) {
                ForEach(0..<(half * 2), id: \.self) { i in
                    let d = i < half ? half - 1 - i : i - half
                    let env = 1 - 0.55 * pow(CGFloat(d) / CGFloat(max(half - 1, 1)), 2)
                    let h = settled ? 1 : 1.5 + min(levels[d], 1) * 20 * env
                    Capsule().fill(.white)
                        .frame(width: 1.5, height: h)
                        .opacity(0.5 + 0.5 * env)
                }
            }
            .opacity(settled ? 0 : 1)
            Rectangle().fill(.white.opacity(0.20))
                .frame(width: Self.width, height: 1)
                .overlay {
                    if shimmer {
                        LinearGradient(colors: [.white.opacity(0), .white.opacity(0.95), .white.opacity(0)],
                                       startPoint: .leading, endPoint: .trailing)
                            .frame(width: 44)
                            .offset(x: (sweep - 0.5) * Self.width)
                    }
                }
                .clipped()
                .opacity(settled ? 1 : 0)
        }
        .frame(width: Self.width, height: 24)
        .animation(settled ? Ink.spring : .linear(duration: 0.045), value: levels)
        .animation(Ink.spring, value: settled)
    }
}

/// Fades the top `top` points (older lines scrolling away).
private struct EdgeFade: View {
    let top: CGFloat
    var body: some View {
        VStack(spacing: 0) {
            // Mostly gone: the older line only hints that there is more above.
            LinearGradient(colors: [.black.opacity(0), .black.opacity(0.14)], startPoint: .top, endPoint: .bottom).frame(height: top)
            Color.black
        }
    }
}

/// The freeze: the last line fades toward the bottom when the prompt runs past the window.
private struct BottomFade: View {
    let amount: CGFloat
    var body: some View {
        VStack(spacing: 0) {
            Color.black
            LinearGradient(colors: [.black, .black.opacity(Double(1 - 0.92 * amount))], startPoint: .top, endPoint: .bottom)
                .frame(height: 16)
        }
    }
}
