import AppKit
import SwiftUI

/// Streamer mode: a clean, always-on-top window an OBS window capture can grab. What you said (slop struck
/// through) above what the AI got. Ink, large type, draggable anywhere, remembers where you left it.
/// Unlocked by saying "chat, watch this"; toggled from the menu bar menu.
@MainActor
final class StreamerOverlay: ObservableObject {
    static let shared = StreamerOverlay()
    static let size = NSSize(width: 640, height: 360)

    @Published private(set) var saidText = ""
    @Published private(set) var promptText = ""
    @Published private(set) var listening = false
    private var panel: NSPanel?

    var isOn: Bool { panel?.isVisible ?? false }

    /// Restores the overlay after a relaunch if it was on.
    func restore() { if Personality.streamerUnlocked, Personality.streamerOn { show() } }

    func toggle() { isOn ? hide() : show() }

    func show() {
        let p = panel ?? make()
        panel = p
        p.orderFrontRegardless()
        Personality.streamerOn = true
    }

    func hide() {
        panel?.orderOut(nil)
        Personality.streamerOn = false
    }

    // Feeds from the pill. Cheap no-ops while the overlay is off.
    func live(_ partial: String) {
        guard isOn else { return }
        listening = true; saidText = partial; promptText = ""
    }
    func said(_ said: String, prompt: String) {
        guard isOn else { return }
        listening = false; saidText = said; promptText = prompt
    }
    func prompt(_ text: String) {
        guard isOn else { return }
        promptText = text
    }

    /// Preview support: a frozen state without a window.
    func stage(said: String, prompt: String, listening: Bool = false) {
        saidText = said; promptText = prompt; self.listening = listening
    }

    private func make() -> NSPanel {
        let p = NSPanel(contentRect: NSRect(origin: .zero, size: Self.size),
                        styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        p.level = .floating
        p.isFloatingPanel = true
        p.hidesOnDeactivate = false
        p.isMovableByWindowBackground = true
        p.backgroundColor = .clear
        p.isOpaque = false
        p.hasShadow = true
        p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        p.title = "slopTranslate Streamer"   // what OBS lists in its window picker
        p.contentView = NSHostingView(rootView: StreamerOverlayView(overlay: self))
        if !p.setFrameUsingName("slopTranslate.streamer") {
            if let s = NSScreen.main?.visibleFrame {
                p.setFrameOrigin(NSPoint(x: s.maxX - Self.size.width - 32, y: s.minY + 32))
            }
        }
        p.setFrameAutosaveName("slopTranslate.streamer")
        return p
    }
}

struct StreamerOverlayView: View {
    @ObservedObject var overlay: StreamerOverlay

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack {
                label("said")
                Spacer()
                let sc = Slop.score(overlay.saidText)
                if !overlay.listening, sc.score >= 1 {
                    label("−\(Slop.struck(overlay.saidText).filter(\.slop).count) slop  ·  \(sc.score)%")
                        .monospacedDigit()
                }
            }
            Group {
                if overlay.saidText.isEmpty {
                    Text("Waiting for the next prompt").foregroundStyle(.white.opacity(0.40))
                } else if overlay.listening {
                    Text(overlay.saidText).foregroundStyle(.white.opacity(0.72))
                } else {
                    StruckText(said: overlay.saidText, ink: .white, keep: 0.72, slop: 0.36)
                }
            }
            .font(Ink.text(19))
            .lineSpacing(3)
            .lineLimit(3)
            .padding(.top, 8)

            Rectangle().fill(.white.opacity(0.12)).frame(height: 1).padding(.vertical, 20)

            label("what the AI got")
            Text(overlay.promptText.isEmpty ? (overlay.listening || !overlay.saidText.isEmpty ? "…" : " ") : overlay.promptText)
                .font(Ink.text(21, .medium))
                .foregroundStyle(.white.opacity(0.94))
                .lineSpacing(4)
                .padding(.top, 8)
                .frame(maxHeight: .infinity, alignment: .topLeading)
                .mask(VStack(spacing: 0) {
                    Color.black
                    LinearGradient(colors: [.black, .clear], startPoint: .top, endPoint: .bottom).frame(height: 28)
                })
            HStack(spacing: 7) {
                SettleWave().stroke(.white.opacity(0.40), style: StrokeStyle(lineWidth: 1.3, lineCap: .round, lineJoin: .round))
                    .frame(width: 18, height: 6)
                Text("slopTranslate").font(Ink.text(11, .medium)).foregroundStyle(.white.opacity(0.40))
            }
        }
        .padding(.horizontal, 32).padding(.top, 28).padding(.bottom, 22)
        .frame(width: StreamerOverlay.size.width, height: StreamerOverlay.size.height, alignment: .topLeading)
        .background(RoundedRectangle(cornerRadius: 20, style: .continuous).fill(Ink.pillBlack))
        .overlay(RoundedRectangle(cornerRadius: 20, style: .continuous).strokeBorder(.white.opacity(0.12), lineWidth: 1))
        .environment(\.colorScheme, .dark)
    }

    private func label(_ s: String) -> some View {
        Text(s).font(Ink.text(12, .medium)).foregroundStyle(.white.opacity(0.40))
    }
}

/// What you said, with the slop words struck through and dimmed. One Text, so it wraps like normal text.
struct StruckText: View {
    let said: String
    var ink: Color = Ink.ink
    var keep: Double = 1
    var slop: Double = 0.4

    var body: some View { text }
}
