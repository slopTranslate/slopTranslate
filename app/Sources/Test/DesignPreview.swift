import AppKit
import SwiftUI

/// `--design-preview <outdir>`: renders every pill state and every window to 2x PNGs, offscreen.
/// No permissions are asked, no window is ordered on screen, nothing is written outside `outdir`.
@MainActor
enum DesignPreview {
    static func run(outDir: String) -> Int32 {
        let dir = URL(fileURLWithPath: outDir, isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        PillModel.previewMode = true  // never touch the real one-time flags from a preview run
        // A throwaway dictionary, so the Dictionary page renders sample rows and never touches the real file.
        let realDictionary = DictionaryStore.shared
        defer { DictionaryStore.shared = realDictionary }
        let sampleDict = DictionaryStore(url: dir.appendingPathComponent("dictionary-preview.json"))
        sampleDict.clear()
        sampleDict.add(heard: "", meant: "Cerebras", source: .added)
        sampleDict.add(heard: "super base", meant: "Supabase", source: .learned)
        sampleDict.add(heard: "Kenya", meant: "Can you", source: .learned)
        sampleDict.add(heard: "taxes", meant: "texts", source: .learned)
        DictionaryStore.shared = sampleDict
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
        // Morph frames: the prompt starts typing at now - elapsed, with the real rhythm (28 ms/word, line beats).
        func morph(_ elapsed: Double) -> (PillModel) -> Void {
            { $0.stage(.streaming, partial: said, prompt: prompt, morphStart: now.addingTimeInterval(-elapsed)) }
        }
        let stages: [Stage] = [
            ("pill-01-recording", { $0.stage(.recording, levels: levels) }),
            ("pill-02-recording-words", { $0.stage(.recording, partial: said, levels: levels) }),
            ("pill-03-recording-overflow", { $0.stage(.recording, partial: longSaid, levels: levels) }),
            ("pill-04-released-holding", { $0.stage(.processing, partial: said, levels: levels) }),
            ("pill-04b-released-tryhard", { $0.stage(.processing, partial: said, levels: levels, mode: .expand) }),
            ("pill-09-done-line", { $0.stage(.done, terms: terms) }),
            ("pill-09b-done-chips-alt", { _ in PillView.doneChips = true }),
            ("pill-10-pasted-plain", { $0.stage(.done) }),
            ("pill-10b-pasted-as-said", { $0.stage(.done, partial: "one, two, three", asSaid: true) }),
            ("pill-11-fallback", { $0.stage(.done, note: "AI unavailable, pasted your words") }),
            ("pill-12-raw", { $0.stage(.done, raw: true) }),
            ("pill-13-cancelled", { $0.stage(.message, note: "Cancelled, nothing pasted", kind: .cancelled) }),
            ("pill-14-nothing-heard", { $0.stage(.message, note: "Nothing heard, nothing pasted", kind: .nothingHeard) }),
            ("pill-15-copied-only", { $0.stage(.message, note: "Copied. Press ⌘V", kind: .copied) }),
            ("pill-16-hint", { $0.stage(.hint) }),
            ("pill-17-first-unslop", { $0.stage(.done, terms: Array(terms.prefix(3)), firstUnslop: true) }),
        ]
        for (name, setup) in stages {
            let m = PillModel()
            if name.hasPrefix("pill-09b") { m.stage(.done, terms: terms) }
            setup(m)
            save(name, pill(m, frozen: now))
            PillView.doneChips = false
        }
        // The prompt inside the morph, in both typefaces: SF Pro Text Medium 13 (default) and SF Mono 12.
        // 05 first line typing, 06 two lines in (your words pushed down), 07 window nearly full, 08 frozen.
        for mono in [false, true] {
            PillModel.promptMono = mono
            let sfx = mono ? "mono" : "text"
            for (name, dt) in [("pill-05-morph-early", 0.30), ("pill-06-morph-mid", 0.85),
                               ("pill-07-morph-late", 1.45), ("pill-08-morph-frozen", 2.6)] {
                let m = PillModel()
                morph(dt)(m)
                save("\(name)-\(sfx)", pill(m, frozen: now))
            }
        }
        PillModel.promptMono = false

        // The morph through the real scheduling path (startProcessing + appendPreview + showDone), frame by frame.
        do {
            let m = PillModel()
            m.stage(.recording, partial: said, levels: levels)
            m.startProcessing(raw: false)
            let t0 = Date()
            var rest = Substring(prompt)
            while !rest.isEmpty {  // token-sized chunks, as the model streams them
                let n = min(rest.count, Int.random(in: 3...9))
                m.appendPreview(String(rest.prefix(n)))
                rest = rest.dropFirst(n)
            }
            m.showDone(terms: terms, note: nil)
            let end = m.morphEnd.timeIntervalSince(t0)
            print(String(format: "real-path morph: %d words in window, overflow=%@, ends %.2f s after release",
                         m.prompt.filter { !$0.isBreak }.count, m.promptOverflows ? "yes" : "no", end))
            for (k, dt) in [0.0, 0.1, 0.2, 0.35, 0.6, 0.9, 1.2, end].enumerated() {
                save("morph-frame-\(k)-\(Int(dt * 1000))ms", pill(m, frozen: t0.addingTimeInterval(dt)))
            }
            m.hide()
        }

        // Onboarding: always the black stage.
        let loop = MorphLoop.self
        for (name, t) in [("a-holding", 0.9), ("b-typing", loop.morphAt + 0.45), ("c-result", loop.resultAt + 0.7),
                          ("d-fading", loop.resultAt + 1.5 + 0.3)] {
            save("onboarding-0-loop-\(name)", window(OnboardingView(onDone: {}, preview: .init(mic: false, ax: false, hadKey: false),
                                                                    loopTime: t), size: NSSize(width: 640, height: OnboardingView.height), dark: true))
        }
        print(String(format: "onboarding loop: result at %.2f s, period %.2f s", loop.resultAt, loop.period))
        let resultT = loop.resultAt + 0.7
        let onboardingStates: [(String, OnboardingState, String, String?)] = [
            ("onboarding-1-hear", .init(mic: false, ax: false, hadKey: false), "", nil),
            ("onboarding-2-type", .init(mic: true, ax: false, hadKey: false), "", nil),
            ("onboarding-2b-type-guide", .init(mic: true, ax: false, axAsked: true, hadKey: false), "", nil),
            ("onboarding-3-brain", .init(mic: true, ax: true, hadKey: false), "", nil),
            ("onboarding-3b-brain-bad-key", .init(mic: true, ax: true, hadKey: false), "csk-not-a-real-key-000000000",
             "That key didn't work. Check it and paste again."),
            ("onboarding-4-handoff", .init(mic: true, ax: true, hadKey: false, brainDone: true), "", nil),
        ]
        for (name, st, k, err) in onboardingStates {
            save(name, window(OnboardingView(onDone: {}, preview: st, loopTime: resultT, previewKeyText: k, previewKeyError: err),
                              size: NSSize(width: 640, height: OnboardingView.height), dark: true))
        }

        // Settings and History, both appearances.
        let entries = sampleHistory(now: now)
        for dark in [true, false] {
            let sfx = dark ? "dark" : "light"
            save("settings-\(sfx)", window(SettingsView(), size: NSSize(width: 520, height: 640), dark: dark))
            save("history-empty-\(sfx)", window(HistoryList(entries: [], termsLearned: 0, now: now),
                                                size: NSSize(width: 620, height: 640), dark: dark))
            save("history-filled-\(sfx)",
                 window(HistoryList(entries: entries, termsLearned: Set(entries.flatMap(\.terms)).count, now: now,
                                    hoveredPreview: entries[0].id),
                        size: NSSize(width: 620, height: 640), dark: dark))
        }
        save("settings-model-edit-light", window(SettingsView(previewEditing: true), size: NSSize(width: 520, height: 640), dark: false))
        save("history-clear-confirm-dark",
             window(HistoryList(entries: entries, termsLearned: 9, now: now, confirmPreview: true),
                    size: NSSize(width: 620, height: 640), dark: true))
        save("menubar-glyph", menuBarStrip())
        // Same chips through both render paths, to tell real artifacts from capture artifacts.
        let chips = HStack(spacing: 6) { ForEach(terms, id: \.self) { TermChip(term: $0) } }.padding(16).background(Ink.surface)
        save("zz-chips-window-path", window(chips, size: NSSize(width: 560, height: 56), dark: true))
        let ir = ImageRenderer(content: chips.environment(\.colorScheme, .dark).frame(width: 560, height: 56))
        ir.scale = 2
        save("zz-chips-imagerenderer-path", ir.cgImage.flatMap { NSBitmapImageRep(cgImage: $0).representation(using: .png, properties: [:]) })

        // MARK: Personality
        let sloppy = "yo chat, uh so the jump in my game feels kinda floaty bro, like make it feel good like celeste"
        let sc = Slop.score(sloppy)
        print("slop_score: \(sc.score)% slop, \(sc.removedWords) words, spans \(sc.spans.map { "\($0.kind)" }), "
              + "drips \(Slop.dripKinds(PillModel.words(sloppy), sc).compactMap { $0 }.count) words")
        let pPrompt = "The jump in this Unity 2D game feels floaty. Make it tight and responsive, like Celeste, with the "
            + "platformer tools that fit: a faster fall than rise, a jump height the player controls, coyote time."
        // The drip, frame by frame (release at now - dt). Then the prompt types in once the gaps have closed.
        for (name, dt) in [("0-strike", 0.11), ("1-falling", 0.22), ("2-closing", 0.36), ("3-closed", 0.52)] {
            let m = PillModel()
            m.stage(.processing, partial: sloppy, levels: levels, dripAt: now.addingTimeInterval(-dt))
            save("pill-18-drip-\(name)", pill(m, frozen: now))
        }
        do {
            let m = PillModel()
            m.stage(.streaming, partial: sloppy, prompt: pPrompt, morphStart: now.addingTimeInterval(-0.5), dripAt: now.addingTimeInterval(-0.9))
            save("pill-18-drip-4-then-typing", pill(m, frozen: now))
            let rm = PillModel()
            rm.stage(.processing, partial: sloppy, levels: levels, dripAt: now.addingTimeInterval(-0.2))
            save("pill-18-drip-5-reduce-motion-mid", pill(rm, frozen: now, reduceMotion: true))
        }
        // Real path: the whole prompt arrives instantly (a fast model). The first prompt word must still wait for
        // the drip, so the two never overlap; and with no slop there is no wait at all.
        for (label, text) in [("sloppy", sloppy), ("clean", "make the jump less floaty in my unity game")] {
            let m = PillModel()
            m.stage(.recording, partial: text, levels: levels)
            let t0 = Date()
            m.startProcessing(raw: false)
            m.appendPreview(pPrompt)
            m.showDone(terms: terms, note: nil)
            let first = m.prompt.first?.at?.timeIntervalSince(t0) ?? -1
            print(String(format: "drip real path (%@): %d slop words, drip ends %.3f s, first prompt word %.3f s, morph ends %.2f s",
                         label, m.drip?.count ?? 0, m.drip.map { $0.end.timeIntervalSince(t0) } ?? 0, first, m.morphEnd.timeIntervalSince(t0)))
            if let d = m.drip, let at = m.prompt.first?.at, at < d.end { print("FAILED drip overlaps the prompt"); failed += 1 }
            m.hide()
        }
        // Done with the score, and each easter-egg line.
        let doneStages: [Stage] = [
            ("pill-19-done-slop", { $0.stage(.done, partial: sloppy, terms: terms) }),
            ("pill-19b-done-slop-plain", { $0.stage(.done, partial: sloppy) }),
            ("pill-19c-done-slop-chips-alt", { m in PillView.doneChips = true; m.stage(.done, partial: sloppy, terms: terms) }),
        ] + Egg.allCases.map { egg in ("pill-20-egg-\(egg.rawValue)", { $0.stage(.done, partial: sloppy, terms: terms, egg: egg) }) }
        for (name, setup) in doneStages {
            let m = PillModel()
            setup(m)
            save(name, pill(m, frozen: now))
            PillView.doneChips = false
        }
        // Egg rules, as a logic check (pure, no defaults touched).
        let never: (Egg) -> Date? = { _ in nil }
        let checks: [(String, Egg?, Egg?)] = [
            ("chat", Personality.pick(said: "chat, the sword is so bad", score: Slop.score("chat, the sword is so bad"), count: 5, unlocked: true, last: never), .chat),
            ("swear", Personality.pick(said: "make this damn button work", score: Slop.score("make this damn button work"), count: 5, unlocked: true, last: never), .swear),
            ("unlock", Personality.pick(said: "Chat, watch this.", score: Slop.score("Chat, watch this."), count: 5, unlocked: false, last: never), .streamerUnlocked),
            ("no re-unlock", Personality.pick(said: "make it blue, chat watch this", score: Slop.score("make it blue, chat watch this"), count: 5, unlocked: true, last: { $0 == .chat ? now : nil }), nil),
            ("100th", Personality.pick(said: "make it blue", score: .zero, count: 100, unlocked: true, last: never), .cracked100),
            ("100th once", Personality.pick(said: "make it blue", score: .zero, count: 101, unlocked: true, last: { $0 == .cracked100 ? now.addingTimeInterval(-9e5) : nil }), nil),
            ("certified", Personality.pick(said: "uh um like", score: SlopScore(score: 96, fillers: [:], removedWords: 3, spans: []), count: 5, unlocked: true, last: never), .certified),
            ("cooldown", Personality.pick(said: "chat, the sword", score: Slop.score("chat, the sword"), count: 5, unlocked: true, last: { $0 == .chat ? now.addingTimeInterval(-7200) : nil }), nil),
            ("quiet gap", Personality.pick(said: "this damn sword", score: Slop.score("this damn sword"), count: 5, unlocked: true, last: { $0 == .chat ? now.addingTimeInterval(-600) : nil }), nil),
            ("clean", Personality.pick(said: "make the header sticky", score: Slop.score("make the header sticky"), count: 5, unlocked: true, last: never), nil),
        ]
        for (name, got, want) in checks {
            let ok = got == want
            if !ok { failed += 1 }
            print("egg \(name): \(got?.rawValue ?? "none") \(ok ? "ok" : "FAILED (want \(want?.rawValue ?? "none"))")")
        }

        // History with this week's stats, the Slop Report, the streamer overlay, both taglines.
        let week = sampleWeek(now: now)
        let ws = SlopStats.week(week, now: now)
        print("week: \(ws.prompts) prompts, \(ws.slopPercent)% slop, \(ws.wordsCut) words cut, top \(ws.topFillers.map { "\($0.phrase)×\($0.count)" })")
        for dark in [true, false] {
            save("history-stats-\(dark ? "dark" : "light")",
                 window(HistoryList(entries: week, termsLearned: Set(week.flatMap(\.terms)).count, now: now, hoveredPreview: week[0].id),
                        size: NSSize(width: 620, height: 640), dark: dark))
            save("slop-report-window-\(dark ? "dark" : "light")",
                 window(SlopReportView(previewStats: ws), size: SlopReportView.windowSize, dark: dark))
        }
        save("slop-report-card", SlopReportCard.png(ws))
        save("slop-report-card-empty", SlopReportCard.png(SlopStats.week([], now: now)))
        StreamerOverlay.shared.stage(said: sloppy, prompt: pPrompt)
        save("streamer-overlay", window(StreamerOverlayView(overlay: .shared), size: StreamerOverlay.size, dark: true))
        StreamerOverlay.shared.stage(said: "okay so like when I hit the enemies it doesn't feel like", prompt: "", listening: true)
        save("streamer-overlay-listening", window(StreamerOverlayView(overlay: .shared), size: StreamerOverlay.size, dark: true))
        StreamerOverlay.shared.stage(said: "", prompt: "")
        for (k, line) in OnboardingView.taglines.enumerated() {
            OnboardingView.tagline = line
            save("onboarding-0-tagline-\(k == 0 ? "a-default" : "b-alt")",
                 window(OnboardingView(onDone: {}, preview: .init(mic: false, ax: false, hadKey: false), loopTime: MorphLoop.resultAt + 0.7),
                        size: NSSize(width: 640, height: OnboardingView.height), dark: true))
        }
        OnboardingView.tagline = OnboardingView.taglines[0]
        save("onboarding-0-loop-drip", window(OnboardingView(onDone: {}, preview: .init(mic: false, ax: false, hadKey: false),
                                                             loopTime: MorphLoop.dripAt + 0.22),
                                              size: NSSize(width: 640, height: OnboardingView.height), dark: true))
        // The main window: every tab, both appearances, on sample data (never the real history or defaults).
        let hubEntries = week
        func hubData(mic: Bool = true, ax: Bool = true, hasModel: Bool = true, entries: [HistoryEntry]? = nil,
                     streamer: Bool = true) -> HubData {
            let es = entries ?? hubEntries
            return HubData(entries: es, termsLearned: Set(es.flatMap(\.terms)).count, now: now, mic: mic, ax: ax,
                           hasModel: hasModel, hotkey: .fn, weekStats: SlopStats.week(es, now: now),
                           streamerUnlocked: streamer, isPreview: true)
        }
        func hub(_ name: String, _ tab: HubTab, page: SettingsPage = .shortcut, dark: Bool, data: HubData,
                 size: NSSize = HubView.size) {
            let r = HubRouter(defaults: nil)
            r.tab = tab
            r.settingsPage = page
            save(name, window(HubView(router: r, data: data), size: size, dark: dark))
        }
        for dark in [true, false] {
            let sfx = dark ? "dark" : "light"
            hub("hub-1-home-\(sfx)", .home, dark: dark, data: hubData())
            hub("hub-2-history-\(sfx)", .history, dark: dark, data: hubData())
            hub("hub-3-slop-report-\(sfx)", .slopReport, dark: dark, data: hubData())
            hub("hub-4-settings-shortcut-\(sfx)", .settings, page: .shortcut, dark: dark, data: hubData())
            hub("hub-5-setup-\(sfx)", .setup, dark: dark, data: hubData(ax: false))
        }
        for (k, page) in SettingsPage.allCases.enumerated() where page != .shortcut {
            hub("hub-4\(Character(UnicodeScalar(UInt8(97 + k))))-settings-\(page.rawValue)-dark", .settings, page: page, dark: true, data: hubData())
        }
        hub("hub-4f-settings-personality-locked-light", .settings, page: .personality, dark: false, data: hubData(streamer: false))
        hub("hub-4g-settings-dictionary-light", .settings, page: .dictionary, dark: false, data: hubData())
        DictionaryStore.shared = DictionaryStore(url: dir.appendingPathComponent("dictionary-preview-empty.json"))
        DictionaryStore.shared.clear()
        hub("hub-4h-settings-dictionary-empty-light", .settings, page: .dictionary, dark: false, data: hubData())
        DictionaryStore.shared = sampleDict
        hub("hub-1b-home-empty-no-key-light", .home, dark: false, data: hubData(hasModel: false, entries: []))
        hub("hub-1c-home-needs-permissions-dark", .home, dark: true, data: hubData(mic: false, ax: false))
        hub("hub-5b-setup-all-done-light", .setup, dark: false, data: hubData())
        hub("hub-6-min-size-settings-model-light", .settings, page: .model, dark: false, data: hubData(), size: HubView.minSize)
        hub("hub-6b-large-slop-report-dark", .slopReport, dark: true, data: hubData(), size: NSSize(width: 1100, height: 820))
        do {
            let r = ImageRenderer(content: AppIcon.view.frame(width: 1024, height: 1024)); r.scale = 0.25
            save("hub-dock-icon", r.cgImage.flatMap { NSBitmapImageRep(cgImage: $0).representation(using: .png, properties: [:]) })
        }

        // Word spacing: SwiftUI's own line vs the per-word layout the morph uses. They must match.
        do {
            let line = "Make the jump feel tight and responsive, like Celeste. Use"
            let ws = PillModel.words(line)
            let lay = WordLayout.layout(ws, mono: false, size: 13, width: 600, medium: true)
            let whole = (line as NSString).size(withAttributes: [.font: WordLayout.nsFont(mono: false, size: 13, medium: true)]).width
            let drift = lay.width - whole
            print(String(format: "word spacing: per-word layout %.1f pt vs whole line %.1f pt (drift %.2f pt)", lay.width, whole, drift))
            if abs(drift) > 1.5 { print("FAILED word spacing drifts from SwiftUI's own line"); failed += 1 }
            let v = VStack(alignment: .leading, spacing: 8) {
                Text(line).font(Ink.text(13, .medium)).foregroundStyle(.white).fixedSize()
                ZStack(alignment: .topLeading) {
                    ForEach(lay.items, id: \.index) { it in
                        Text(ws[it.index]).font(Ink.text(13, .medium)).foregroundStyle(.white).fixedSize().offset(x: it.x)
                    }
                }
                .frame(width: 440, height: 18, alignment: .topLeading)
            }
            .padding(16).frame(width: 480, height: 80, alignment: .topLeading).background(Color.black)
            let r = ImageRenderer(content: v); r.scale = 2
            save("zz-word-spacing-check", r.cgImage.flatMap { NSBitmapImageRep(cgImage: $0).representation(using: .png, properties: [:]) })
        }

        print(written.joined(separator: "\n"))
        print("\(written.count) PNGs in \(dir.path)")
        return failed == 0 ? 0 : 1
    }

    // MARK: - Renderers

    /// Pill over a neutral desktop-like backdrop, via ImageRenderer (pure SwiftUI, no window).
    private static func pill(_ m: PillModel, frozen: Date, reduceMotion: Bool = false) -> Data? {
        let view = ZStack {
            LinearGradient(colors: [Color(white: 0.80), Color(white: 0.64)], startPoint: .top, endPoint: .bottom)
            PillView(model: m, frozen: frozen, forceReduceMotion: reduceMotion)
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
        NSAppearance.current = w.appearance
        host.cacheDisplay(in: host.bounds, to: rep)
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

    /// v2 voice: plain English, the what not the how, vocabulary offered as options. No px, ms or CSS.
    static func sampleHistory(now: Date) -> [HistoryEntry] {
        func e(_ ago: TimeInterval, _ said: String, _ out: String, _ app: String, _ dom: String, _ terms: [String], _ ms: Int) -> HistoryEntry {
            HistoryEntry(date: now.addingTimeInterval(-ago), said: said, output: out, mode: "sharpen", app: app, domains: [dom],
                         terms: terms, fellBack: false, latencyMs: ms)
        }
        return [
            e(40, "uh so the jump in my game feels kinda floaty bro, make it feel good like celeste, it's unity 2d",
              "The jump in this Unity 2D game feels floaty. Make it tight and responsive, like Celeste, with the platformer tools that fit: a faster fall than rise, a jump height the player controls, coyote time, jump buffering. Change only the jump, then play-test it.",
              "Cursor", "game-dev", ["coyote time", "jump buffering", "faster fall"], 496),
            e(60 * 14, "yo make the button like pop more, it's literally invisible",
              "The main button gets lost on the page. Make it the clear focal point: stronger contrast, a little more room around it, a quiet hover response. Keep the brand color and the layout as they are.",
              "Claude", "web-design", ["focal point", "hover response"], 431),
            e(60 * 60 * 3, "a moody cyberpunk street at night, rainy, kinda like blade runner but not purple",
              "A narrow cyberpunk street at night in heavy rain, wet asphalt holding neon reflections, teal and amber light with no purple, haze hanging in the air, a low wide cinematic angle --ar 21:9",
              "Midjourney", "image-gen", ["neon reflections", "haze", "cinematic angle"], 512),
            e(60 * 60 * 26, "um the login thing is broken again, it like logs me in and then sends me straight back, what the hell",
              "After I log in, the app sends me straight back to the login page. Find the root cause and fix it so I stay logged in, and show me how you checked it.",
              "Cursor", "coding", ["root cause"], 388),
            e(60 * 60 * 50, "the cards jump in weird when I scroll, it's janky, like basically janky",
              "The cards jump in awkwardly when I scroll. Make the reveal feel smooth and calm. A soft fade-and-rise with a slight stagger could work, or no animation if the page is better without it.",
              "Claude", "web-design", ["fade-and-rise", "stagger"], 455),
        ]
    }

    /// A fuller week for the Slop Report and the History stats: the samples plus more sloppy says over 7 days.
    static func sampleWeek(now: Date) -> [HistoryEntry] {
        let more: [(String, [String])] = [
            ("okay so like when I hit the enemies it doesn't feel like anything bro, there's no oomph", ["hit-stop", "knockback", "hit flash"]),
            ("uh basically make the hero section look premium, like linear or something, you know", ["hairline structure", "dense type"]),
            ("chat is this real, the music needs to like slap harder in the drop", ["drop", "sidechain"]),
            ("um so like the dashboard looks cheap, make it look expensive bro", ["calm density"]),
            ("like literally just make the onboarding shorter, nobody reads it", []),
            ("yo uh the app is so slow when there's like a lot of orders", ["at scale"]),
            ("so basically I want a cozy cafe wallpaper, like kinda nostalgic, for my phone", ["film grain", "dusk light"]),
        ]
        var out = sampleHistory(now: now)
        for k in 0..<17 {
            let (said, terms) = more[k % more.count]
            out.append(HistoryEntry(date: now.addingTimeInterval(-Double(k + 1) * 31_000), said: said, output: "…", mode: "sharpen",
                                    app: "Cursor", domains: [], terms: terms,
                                    fellBack: false, latencyMs: 450))
        }
        return out.sorted { $0.date > $1.date }
    }
}
