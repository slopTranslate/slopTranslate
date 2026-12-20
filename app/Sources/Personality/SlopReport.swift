import AppKit
import SwiftUI
import UniformTypeIdentifiers

/// The weekly Slop Report: a black-and-white 1080 x 1350 card made to be screenshotted and posted.
/// Editorial, not a dashboard: one huge number, your own words with the slop struck through, the tagline.
struct SlopReportCard: View {
    let stats: SlopStats
    static let size = CGSize(width: 540, height: 675)
    static let tagline = "You write the slop. We do the rest."

    private let ink = Color.white
    private var empty: Bool { stats.prompts == 0 }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .firstTextBaseline) {
                HStack(spacing: 8) {
                    SettleWave().stroke(ink, style: StrokeStyle(lineWidth: 1.8, lineCap: .round, lineJoin: .round))
                        .frame(width: 22, height: 8)
                    Text("slopTranslate").font(Ink.text(14, .semibold)).foregroundStyle(ink)
                }
                Spacer()
                VStack(alignment: .trailing, spacing: 3) {
                    Text("Slop Report").font(Ink.text(14, .semibold)).foregroundStyle(ink)
                    Text(stats.range).font(Ink.text(12)).foregroundStyle(ink.opacity(0.48))
                }
            }

            Text(empty ? "0%" : "\(stats.slopPercent)%")
                .font(.system(size: 148, weight: .semibold).monospacedDigit())
                .tracking(-148 * 0.045)
                .foregroundStyle(ink)
                .padding(.top, 14)
                .padding(.leading, -6)   // optical: the big numeral's side bearing
            Text("slop removed").font(Ink.text(22, .medium)).tracking(-0.3).foregroundStyle(ink)
                .padding(.top, -10)
            Text("of everything I said to AI this week").font(Ink.text(14)).foregroundStyle(ink.opacity(0.48))
                .padding(.top, 4)

            HStack(alignment: .top, spacing: 0) {
                stat("\(stats.prompts)", stats.prompts == 1 ? "prompt" : "prompts")
                stat("\(stats.wordsCut)", "slop words cut")
                stat("\(stats.termsAdded)", "expert terms added")
            }
            .padding(.top, 30)

            rule.padding(.top, 26)
            HStack(alignment: .top, spacing: 28) {
                fillers.frame(width: 196, alignment: .topLeading)
                mostCracked.frame(maxWidth: .infinity, alignment: .topLeading)
            }
            .padding(.top, 20)

            Spacer(minLength: 0)
            rule
            HStack(alignment: .firstTextBaseline) {
                Text(Self.tagline).font(Ink.text(15, .semibold)).tracking(-0.2).foregroundStyle(ink)
                Spacer()
                Text("sloptranslate.com").font(Ink.text(12)).foregroundStyle(ink.opacity(0.48))
            }
            .padding(.top, 16)
        }
        .padding(.horizontal, 40).padding(.top, 38).padding(.bottom, 32)
        .frame(width: Self.size.width, height: Self.size.height, alignment: .topLeading)
        .background(Color.black)
        .environment(\.colorScheme, .dark)
    }

    private var rule: some View { Rectangle().fill(ink.opacity(0.16)).frame(height: 1) }

    private func stat(_ n: String, _ label: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(empty ? "0" : n).font(.system(size: 30, weight: .semibold).monospacedDigit()).tracking(-0.6).foregroundStyle(ink)
            Text(label).font(Ink.text(12)).foregroundStyle(ink.opacity(0.48))
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func heading(_ s: String) -> some View {
        Text(s).font(Ink.text(12, .medium)).foregroundStyle(ink.opacity(0.48)).padding(.bottom, 12)
    }

    private var fillers: some View {
        VStack(alignment: .leading, spacing: 0) {
            heading("Top fillers")
            if stats.topFillers.isEmpty {
                Text("None yet").font(Ink.text(14)).foregroundStyle(ink.opacity(0.48))
            }
            let top = max(stats.topFillers.first?.count ?? 1, 1)
            ForEach(Array(stats.topFillers.prefix(5).enumerated()), id: \.offset) { i, f in
                HStack(spacing: 10) {
                    Text(f.phrase).font(Ink.text(14, i == 0 ? .semibold : .regular))
                        .foregroundStyle(ink.opacity(i == 0 ? 1 : 0.80))
                        .lineLimit(1).frame(width: 72, alignment: .leading)
                    GeometryReader { g in
                        Capsule().fill(ink.opacity(i == 0 ? 1 : 0.56))
                            .frame(width: max(3, g.size.width * CGFloat(f.count) / CGFloat(top)), height: 3)
                            .frame(maxHeight: .infinity, alignment: .center)
                    }
                    .frame(height: 18)
                    Text("\(f.count)").font(Ink.text(13).monospacedDigit()).foregroundStyle(ink.opacity(0.64))
                        .frame(width: 26, alignment: .trailing)
                }
                .frame(height: 24)
            }
        }
    }

    private var mostCracked: some View {
        VStack(alignment: .leading, spacing: 0) {
            heading("Most cracked prompt")
            if let e = stats.mostCracked {
                (Text("“").foregroundStyle(ink.opacity(0.48)) + StruckText(said: e.said, ink: ink, keep: 0.92, slop: 0.40).text
                 + Text("”").foregroundStyle(ink.opacity(0.48)))
                    .font(Ink.text(16)).lineSpacing(3).lineLimit(5)
                    .fixedSize(horizontal: false, vertical: true)
                if !e.terms.isEmpty {
                    HStack(alignment: .firstTextBaseline, spacing: 6) {
                        Text("→").foregroundStyle(ink.opacity(0.48))
                        Text(e.terms.prefix(3).joined(separator: ", ")).foregroundStyle(ink.opacity(0.80))
                    }
                    .font(Ink.text(13)).lineLimit(2)
                    .padding(.top, 12)
                }
            } else {
                Text("Hold \(Settings.shared.hotkey == .fn ? "fn" : "right ⌥") and say something sloppy. It lands here.")
                    .font(Ink.text(14)).foregroundStyle(ink.opacity(0.48))
            }
        }
    }

    /// The card as a 2x PNG (1080 x 1350).
    @MainActor static func png(_ stats: SlopStats) -> Data? {
        let r = ImageRenderer(content: SlopReportCard(stats: stats))
        r.scale = 2
        guard let cg = r.cgImage else { return nil }
        return NSBitmapImageRep(cgImage: cg).representation(using: .png, properties: [:])
    }
}

extension StruckText {
    /// The struck sentence as a Text, so it can be concatenated with other Text.
    var text: Text {
        Slop.struck(said).enumerated().reduce(Text("")) { acc, p in
            let sep = Text(p.offset == 0 ? "" : " ")
            let word = Text(p.element.word)
            return acc + sep + (p.element.slop
                ? word.strikethrough(true, color: ink.opacity(slop)).foregroundStyle(ink.opacity(slop))
                : word.foregroundStyle(ink.opacity(keep)))
        }
    }
}

/// The window around the card: the card, then Save, Copy, Share.
struct SlopReportView: View {
    @ObservedObject private var store = HistoryStore.shared
    var previewStats: SlopStats? = nil
    /// Card scale. The main window fits it to the pane's height; nil = the standalone window (0.8, fixed size).
    var fit: CGFloat? = nil
    @State private var copied = false
    @State private var anchor = ShareAnchor.Holder()

    private var stats: SlopStats { previewStats ?? SlopStats.week(store.entries) }
    static let scale: CGFloat = 0.8
    static let windowSize = NSSize(width: 520, height: 680)

    var body: some View {
        VStack(spacing: 0) {
            let scale = fit ?? Self.scale
            SlopReportCard(stats: stats)
                .scaleEffect(scale)
                .frame(width: SlopReportCard.size.width * scale, height: SlopReportCard.size.height * scale)
                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(Ink.hairline, lineWidth: 1))
                .shadow(color: .black.opacity(0.18), radius: 16, y: 6)
                .padding(.top, fit == nil ? 44 : 0)
            HStack(spacing: 10) {
                Button("Save…") { save() }.buttonStyle(InkButtonStyle())
                Button(copied ? "Copied" : "Copy") { copy() }.buttonStyle(InkButtonStyle(prominent: false))
                Button("Share") { share() }.buttonStyle(InkButtonStyle(prominent: false))
                    .background(ShareAnchor(holder: anchor))
            }
            .padding(.top, fit == nil ? 24 : 20)
            Spacer(minLength: 0)
        }
        .frame(width: fit == nil ? Self.windowSize.width : nil, height: fit == nil ? Self.windowSize.height : nil)
        .frame(maxWidth: .infinity)
        .background(Ink.surface)
    }

    private func save() {
        guard let data = SlopReportCard.png(stats) else { return }
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.png]
        panel.nameFieldStringValue = "Slop Report \(stats.range).png".replacingOccurrences(of: "/", with: "-")
        guard panel.runModal() == .OK, let url = panel.url else { return }
        try? data.write(to: url, options: .atomic)
    }

    private func copy() {
        guard let data = SlopReportCard.png(stats), let img = NSImage(data: data) else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.writeObjects([img])
        withAnimation(Ink.quick) { copied = true }
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { withAnimation { copied = false } }
    }

    /// Writes the PNG next to History (Application Support/slopTranslate) and opens the system share picker on it.
    private func share() {
        guard let data = SlopReportCard.png(stats), let view = anchor.view else { return }
        let dir = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("slopTranslate", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("Slop Report.png")
        guard (try? data.write(to: url, options: .atomic)) != nil else { return }
        NSSharingServicePicker(items: [url]).show(relativeTo: view.bounds, of: view, preferredEdge: .minY)
    }
}

/// Gives SwiftUI a real NSView to anchor NSSharingServicePicker to.
struct ShareAnchor: NSViewRepresentable {
    final class Holder { weak var view: NSView? }
    let holder: Holder
    func makeNSView(context: Context) -> NSView { let v = NSView(); holder.view = v; return v }
    func updateNSView(_ nsView: NSView, context: Context) { holder.view = nsView }
}
