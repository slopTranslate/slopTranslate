import AppKit
import SwiftUI

/// `--design-preview <outdir>`: renders every pill state and every window to 2x PNGs, offscreen.
/// No permissions are asked, no window is ordered on screen, nothing is written outside `outdir`.
@MainActor
enum DesignPreview {
    static func run(outDir: String) -> Int32 {
        let dir = URL(fileURLWithPath: outDir, isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        var written: [String] = []
        var failed = 0
        func save(_ name: String, _ data: Data?) {
            guard let data else { print("FAILED \(name)"); failed += 1; return }
            let url = dir.appendingPathComponent(name + ".png")
            try? data.write(to: url)
            written.append(url.path)
        }

        // Pill states.
        let now = Date()
        let said = "uh so the jump in my game feels kinda floaty, make it feel good like celeste, it's unity 2d"
        let longSaid = "okay so on the landing page the hero feels flat and kind of cheap, I want it to feel premium like linear or vercel, "
            + "the headline should hit harder and the button needs to pop more, maybe some subtle motion when you scroll"
        let levels: [CGFloat] = [0.70, 0.78, 0.62, 0.55, 0.66, 0.48, 0.40, 0.46, 0.34, 0.26, 0.30, 0.20, 0.14, 0.10]
        let prompt = """
        Make the player's jump in this Unity 2D project feel tight and responsive, in the spirit of Celeste.
        Add coyote time (~0.1 s) so a jump still registers just after leaving a ledge. Add jump buffering (~0.1 s) so a press just before landing jumps on touchdown. Use variable jump height: cut upward velocity when the button is released early. Raise gravity on the way down (fall multiplier ~2x) and clamp max fall speed.
        Keep the existing input and physics setup; change only the jump logic. Expose every value in the inspector.
        Done when: jumps feel snappy at 60 fps and no input is dropped at ledges.
        """
        let terms = ["coyote time", "jump buffering", "variable jump height", "fall multiplier"]

        typealias Stage = (String, (PillModel) -> Void)
        let stages: [Stage] = [
            ("pill-01-recording", { $0.stage(.recording, levels: levels, at: now) }),
            ("pill-02-recording-words", { $0.stage(.recording, partial: said, levels: levels, at: now) }),
            ("pill-03-recording-overflow", { $0.stage(.recording, partial: longSaid, levels: levels, at: now) }),
            ("pill-04-released-holding", { $0.stage(.processing, partial: said, levels: levels, at: now) }),
            ("pill-05-morph-mid", { $0.stage(.streaming, partial: said, prompt: prompt, shownPromptWords: 11, at: now) }),
            ("pill-06-morph-late", { $0.stage(.streaming, partial: said, prompt: prompt, shownPromptWords: 34, at: now) }),
            ("pill-07-streaming-scrolled", { $0.stage(.streaming, partial: said, prompt: prompt, shownPromptWords: 96, at: now) }),
            ("pill-08-pasted-chips", { $0.stage(.done, at: now, terms: terms) }),
            ("pill-09-pasted-plain", { $0.stage(.done, at: now) }),
            ("pill-10-fallback", { $0.stage(.done, at: now, note: "AI unavailable, pasted your words") }),
            ("pill-11-raw", { $0.stage(.done, at: now, raw: true, mode: "raw") }),
            ("pill-12-cancelled", { $0.stage(.message, at: now, note: "Cancelled, nothing pasted", kind: .cancelled) }),
            ("pill-13-nothing-heard", { $0.stage(.message, at: now, note: "Nothing heard, nothing pasted", kind: .nothingHeard) }),
            ("pill-14-copied-only", { $0.stage(.message, at: now, note: "Copied. Allow Accessibility to auto-paste", kind: .warning) }),
        ]
        for (name, setup) in stages {
            let m = PillModel()
            setup(m)
            save(name, pill(m, frozen: now))
        }

        // The morph through the real scheduling path (startProcessing + appendPreview + showDone), frame by frame.
        do {
            let m = PillModel()
            m.stage(.recording, partial: said, levels: levels, at: now)
            m.startProcessing(raw: false)
            let t0 = Date()
            var rest = Substring(prompt)
            while !rest.isEmpty {  // token-sized chunks, as the model streams them
                let n = min(rest.count, Int.random(in: 3...9))
                m.appendPreview(String(rest.prefix(n)))
                rest = rest.dropFirst(n)
            }
            m.showDone(terms: terms, note: nil)  // the model finished: the rest of the morph lands within ~0.4 s
            for (k, dt) in [0.0, 0.06, 0.12, 0.2, 0.3, 0.45, 0.6, 0.9].enumerated() {
                save("morph-frame-\(k)-\(Int(dt * 1000))ms", pill(m, frozen: t0.addingTimeInterval(dt)))
            }
            m.hide()
        }

        // Windows, both appearances.
        let entries = sampleHistory(now: now)
        for dark in [true, false] {
            let sfx = dark ? "dark" : "light"
            save("onboarding-1-fresh-\(sfx)", window(OnboardingView(onDone: {}, preview: .init(mic: false, ax: false)),
                                                     size: NSSize(width: 560, height: 680), dark: dark))
            save("onboarding-2-accessibility-\(sfx)",
                 window(OnboardingView(onDone: {}, preview: .init(mic: true, ax: false, axAsked: true)),
                        size: NSSize(width: 560, height: 680), dark: dark))
            save("onboarding-3-ready-\(sfx)",
                 window(OnboardingView(onDone: {}, preview: .init(mic: true, ax: true), previewPractice: entries[1]),
                        size: NSSize(width: 560, height: 680), dark: dark))
            save("settings-\(sfx)", window(SettingsView(), size: NSSize(width: 520, height: 760), dark: dark))
            save("history-empty-\(sfx)", window(HistoryList(entries: [], termsLearned: 0, now: now),
                                                size: NSSize(width: 620, height: 640), dark: dark))
            save("history-filled-\(sfx)",
                 window(HistoryList(entries: entries, termsLearned: Set(entries.flatMap(\.terms)).count, now: now,
                                    hoveredPreview: entries[0].id),
                        size: NSSize(width: 620, height: 640), dark: dark))
        }
        save("menubar-glyph", menuBarStrip())
        // Same chips through both render paths, to tell real artifacts from capture artifacts.
        let chips = HStack(spacing: 6) { ForEach(terms, id: \.self) { TermChip(term: $0) } }.padding(16).background(Ink.surface)
        save("zz-chips-window-path", window(chips, size: NSSize(width: 560, height: 56), dark: true))
        let ir = ImageRenderer(content: chips.environment(\.colorScheme, .dark).frame(width: 560, height: 56))
        ir.scale = 2
        save("zz-chips-imagerenderer-path", ir.cgImage.flatMap { NSBitmapImageRep(cgImage: $0).representation(using: .png, properties: [:]) })

        print(written.joined(separator: "\n"))
        print("\(written.count) PNGs in \(dir.path)")
        return failed == 0 ? 0 : 1
    }

    // MARK: - Renderers

    /// Pill over a neutral desktop-like backdrop, via ImageRenderer (pure SwiftUI, no window).
    private static func pill(_ m: PillModel, frozen: Date) -> Data? {
        let view = ZStack {
            LinearGradient(colors: [Color(white: 0.80), Color(white: 0.64)], startPoint: .top, endPoint: .bottom)
            PillView(model: m, frozen: frozen)
        }
        .frame(width: 640, height: 240)
        let r = ImageRenderer(content: view)
        r.scale = 2
        guard let cg = r.cgImage else { return nil }
        return NSBitmapImageRep(cgImage: cg).representation(using: .png, properties: [:])
    }

    /// A window's content view in an offscreen, never-shown window, captured with cacheDisplay at 2x.
    private static func window<V: View>(_ view: V, size: NSSize, dark: Bool) -> Data? {
        let host = NSHostingView(rootView: view.frame(width: size.width, height: size.height))
        let w = NSWindow(contentRect: NSRect(x: -10_000, y: -10_000, width: size.width, height: size.height),
                         styleMask: [.borderless], backing: .buffered, defer: false)
        w.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
        w.isReleasedWhenClosed = false
        w.contentView = host
        host.frame = NSRect(origin: .zero, size: size)
        for _ in 0..<4 {  // let SwiftUI run onAppear and settle layout
            host.layoutSubtreeIfNeeded()
            RunLoop.current.run(until: Date().addingTimeInterval(0.08))
        }
        guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size.width * 2), pixelsHigh: Int(size.height * 2),
                                         bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                         colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else { return nil }
        rep.size = size
        w.effectiveAppearance.performAsCurrentDrawingAppearance {
            host.cacheDisplay(in: host.bounds, to: rep)
        }
        return rep.representation(using: .png, properties: [:])
    }

    /// Menu bar glyph, idle + recording, on a light and a dark bar, drawn at 4x for inspection.
    private static func menuBarStrip() -> Data? {
        let cell = NSSize(width: 44, height: 24), scale: CGFloat = 4
        let size = NSSize(width: cell.width * 4, height: cell.height)
        guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size.width * scale), pixelsHigh: Int(size.height * scale),
                                         bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                         colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else { return nil }
        rep.size = size
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
        for i in 0..<4 {
            let dark = i >= 2
            let rect = NSRect(x: CGFloat(i) * cell.width, y: 0, width: cell.width, height: cell.height)
            (dark ? NSColor(white: 0.12, alpha: 1) : NSColor(white: 0.93, alpha: 1)).setFill()
            rect.fill()
            let glyph = MenuBarGlyph.image(recording: i % 2 == 1)
            let tinted = NSImage(size: glyph.size, flipped: false) { r in
                glyph.draw(in: r)
                (dark ? NSColor.white : NSColor.black).set()
                r.fill(using: .sourceAtop)
                return true
            }
            tinted.draw(in: NSRect(x: rect.midX - glyph.size.width / 2, y: rect.midY - glyph.size.height / 2,
                                   width: glyph.size.width, height: glyph.size.height))
        }
        NSGraphicsContext.restoreGraphicsState()
        return rep.representation(using: .png, properties: [:])
    }

    // MARK: - Sample data

    static func sampleHistory(now: Date) -> [HistoryEntry] {
        [
            HistoryEntry(date: now.addingTimeInterval(-40),
                         said: "uh so the jump in my game feels kinda floaty, make it feel good like celeste, it's unity 2d",
                         output: "Make the player's jump in this Unity 2D project feel tight and responsive, in the spirit of Celeste. Add coyote time (~0.1 s) and jump buffering (~0.1 s). Use variable jump height: cut upward velocity when the button is released early. Raise gravity on the way down (fall multiplier ~2x) and clamp max fall speed.\nKeep the existing input and physics setup; change only the jump logic.\nDone when: jumps feel snappy at 60 fps and no input is dropped at ledges.",
                         mode: "sharpen", app: "Cursor", domains: ["game-dev"],
                         terms: ["coyote time", "jump buffering", "variable jump height"], fellBack: false, latencyMs: 496),
            HistoryEntry(date: now.addingTimeInterval(-60 * 14),
                         said: "make the button pop",
                         output: "Make the primary CTA the clear focal point: raise its contrast against the background, give it 8 px more horizontal padding, and add a 120 ms ease-out hover lift (translateY -1 px, soft shadow). Keep the current brand color and layout.",
                         mode: "sharpen", app: "Claude", domains: ["web-design"],
                         terms: ["focal point", "hover lift", "ease-out"], fellBack: false, latencyMs: 431),
            HistoryEntry(date: now.addingTimeInterval(-60 * 60 * 3),
                         said: "a moody cyberpunk street at night, rainy, kinda like blade runner but not purple",
                         output: "Cinematic wide shot of a narrow cyberpunk street at night, heavy rain, wet asphalt with neon reflections, teal and amber palette (no purple), volumetric haze, 35 mm anamorphic, low camera angle, shallow depth of field --ar 21:9 --style raw",
                         mode: "sharpen", app: "Midjourney", domains: ["image-gen"],
                         terms: ["volumetric haze", "anamorphic", "depth of field"], fellBack: false, latencyMs: 512),
        ]
    }
}
