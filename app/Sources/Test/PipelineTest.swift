import AppKit
import AVFoundation
import Foundation

/// Touches no Keychain and no TCC/AX API, so it never prompts.
/// Headless end-to-end check: audio file -> same Transcriber path as the mic -> engine -> model -> printed report.
/// Flags: --dead-first (unreachable provider first: failover), --recent "said|output" (memory), --mode literal|sharpen|expand, --bundle <id>, --app <name>, --title <window title>, --project <dir>,
///        --realtime (feed audio at speaking speed, like the live mic), --raw, --base-url <url>, --model <id>.
@MainActor
enum PipelineTest {
    static func run(audioPath: String, args: [String]) async -> Int32 {
        func flag(_ name: String) -> String? { args.firstIndex(of: name).flatMap { args.indices.contains($0 + 1) ? args[$0 + 1] : nil } }
        guard let file = try? AVAudioFile(forReading: URL(fileURLWithPath: audioPath)) else {
            print("usage: slopTranslate --pipeline-test <audio file> [--mode m] [--bundle id] [--app name] [--project dir] [--realtime]")
            return 2
        }
        let total = Stopwatch()
        print("== slopTranslate pipeline test")
        let settings = Settings.shared
        // Same as the live app at key down: open the TLS connection while audio is still coming in.
        let keyClock = Stopwatch()
        var chain = ModelRouter.chain(settings: settings)
        if let url = flag("--base-url") { chain = [Endpoint(provider: .guess(baseURL: url), baseURL: url, model: flag("--model") ?? settings.model, apiKey: KeyStore.load())] }
        else if let m = flag("--model"), !chain.isEmpty { chain[0].model = m }
        // --dead-first: put an unreachable provider in front, to watch the failover on a real call.
        if args.contains("--dead-first") { chain.insert(Endpoint(provider: .lmstudio, baseURL: "http://127.0.0.1:9/v1", model: "dead", apiKey: nil), at: 0) }
        print("api key        : \(chain.isEmpty ? "missing" : "found") in \(keyClock.ms) ms (\(KeyStore.root.path)/key[s], no Keychain)")
        print("providers      : \(chain.isEmpty ? "-" : chain.map(\.label).joined(separator: " -> "))")
        if let first = chain.first { LLMClient(config: .init(endpoint: first)).prewarm() }
        await SpeechService.shared.prepare()
        let speech = SpeechService.shared
        let prepMs = total.ms
        guard speech.status == .ready else {  // the SFSpeech fallback would need a TCC prompt: not in a headless test
            print("speech         : SpeechAnalyzer not ready (\(speech.status)); headless test only uses the on-device path")
            return 3
        }

        // 1. Speech: identical begin/append/finish calls to the live recorder, buffer by buffer.
        let t = speech.makeTranscriber()
        var partials = 0
        t.onPartial = { _ in partials += 1 }
        let format = file.processingFormat
        let audioSec = Double(file.length) / format.sampleRate
        let hints = VocabHints.make(bundleID: flag("--bundle"), history: HistoryStore.shared.entries)
        t.begin(inputFormat: format, hints: hints)
        let realtime = args.contains("--realtime")
        let chunk: AVAudioFrameCount = 1024
        while file.framePosition < file.length {
            guard let buf = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: chunk), (try? file.read(into: buf, frameCount: chunk)) != nil else { break }
            t.append(buf)
            if realtime { try? await Task.sleep(for: .seconds(Double(buf.frameLength) / format.sampleRate)) }
        }
        let released = Stopwatch()
        let said = await t.finish()
        let speechMs = released.ms

        guard !said.isEmpty else {  // same rule as the live controller: silence pastes nothing
            print("speech backend : \(t.backend), finalize \(speechMs) ms\ntranscript     : (empty) -> nothing heard, nothing pasted")
            return 1
        }

        // Speech-to-text doubts: counts only (the words stay out of logs).
        let doubts = t.lastUnsure
        print("unsure         : \(doubts.count) stretch(es), \(doubts.filter { !$0.also.isEmpty }.count) with alternatives")
        if args.contains("--speech-only") { print("transcript     : \(said)"); return 0 }  // no model call

        // 2. Context: flags, or a project root to exercise stack detection.
        var ctx = AppContext(appName: flag("--app"), bundleID: flag("--bundle"), windowTitle: flag("--title"))
        if !doubts.isEmpty { ctx.unsure = doubts }
        if let dir = flag("--project") {
            let root = ProjectDetector.walkUp(dir) ?? dir
            ctx.project = .init(root: root, stackHints: ProjectDetector.stackHints(root: root))
        }
        let mode = flag("--mode").flatMap(Mode.init(rawValue:)) ?? .sharpen

        // --recent "said|output|domain,domain": one earlier result in this app 40 s ago (short-term memory).
        let recent: [RecentItem] = flag("--recent").map { r in
            let parts = r.components(separatedBy: "|")
            return [RecentItem(said: parts[0], output: parts.count > 1 ? parts[1] : "",
                               domains: parts.count > 2 ? parts[2].components(separatedBy: ",") : [], kind: nil, ageS: 40)]
        } ?? []

        // 3. Engine + model (streamed).
        let engine = Engines.make()
        let out = await Pipeline(engine: engine).run(
            said: said, mode: mode, context: ctx, raw: args.contains("--raw"), recent: recent,
            router: ModelRouter(chain: chain), onDelta: { _ in })
        let afterRelease = released.ms

        print("speech backend : \(t.backend) (\(speech.locale.identifier)), status \(speech.status), \(partials) partial results")
        print("audio          : \(String(format: "%.2f", audioSec)) s, fed \(realtime ? "in real time" : "as fast as possible")")
        print("engine         : \(engine.name), mode \(mode.rawValue)")
        print("served by      : \(out.servedBy ?? "-")\(out.skipped.isEmpty ? "" : "  [skipped: \(out.skipped.joined(separator: "; "))]")")
        print("speech hints   : \(hints.count) (\(hints.suffix(6).joined(separator: ", ")) ...)")
        print("guard          : \(out.guardFirst.isEmpty ? "ok" : "first: \(out.guardFirst.joined(separator: " "))")\(out.retried ? " -> retry \(out.retryMs) ms, \(out.guardFinal.isEmpty ? "ok" : "still: \(out.guardFinal.joined(separator: " "))")" : "")")
        print("kind           : \(out.request?.kind ?? "-")\(out.request?.followUp == true ? " (follow-up, used recent memory)" : "")")
        print("transcript     : \(said)")
        print("domains        : \(out.request?.domains.joined(separator: ", ") ?? "-")")
        print("target         : \(out.request?.target ?? "-")")
        if let p = ctx.project { print("project        : \(p.root) [\(p.stackHints.joined(separator: ", "))]") }
        print("terms added    : \(out.terms.isEmpty ? "-" : out.terms.joined(separator: ", "))")
        if let note = out.note { print("FALLBACK       : \(note)") }
        print("timings (ms)   : speech setup \(prepMs) | speech finalize after release \(speechMs) | engine \(out.engineMs) | first token \(out.firstTokenMs) | llm total \(out.llmMs) | release->text \(afterRelease)")
        print("-- system prompt (\(out.request?.system.count ?? 0) chars) --")
        print(out.request?.system.prefix(600) ?? "-", (out.request?.system.count ?? 0) > 600 ? "…" : "")
        print("-- prompt --")
        print(out.text)
        return said.isEmpty || out.fellBack ? 1 : 0
    }
}

/// `--context-test [delay]`: waits, then prints what ContextCapture sees in the frontmost app (needs Accessibility).
@MainActor
enum ContextTest {
    static func run(delay: Double) async -> Int32 {
        try? await Task.sleep(for: .seconds(delay))
        let clock = Stopwatch()
        let ctx = await ContextCapture.capture(NSWorkspace.shared.frontmostApplication)
        let enc = JSONEncoder(); enc.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        print(String(decoding: (try? enc.encode(ctx)) ?? Data(), as: UTF8.self))
        print("captured in \(clock.ms) ms, accessibility trusted: \(AXIsProcessTrusted())")
        return 0
    }
}
