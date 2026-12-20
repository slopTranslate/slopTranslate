import Foundation
import AppKit

// Offline unit checks: `make unit`. Network is stubbed (StubServer), keys live in a temp dir, no permissions.
// Exit code = number of failed checks.

Log.toFile = false
nonisolated(unsafe) var failures = 0, passes = 0
func check(_ ok: Bool, _ name: String, _ detail: @autoclosure () -> String = "") {
    if ok { passes += 1; print("  ok    \(name)") } else { failures += 1; print("  FAIL  \(name)  \(detail())") }
}
func section(_ s: String) { print("== \(s)") }

let tmp = FileManager.default.temporaryDirectory.appendingPathComponent("slop-unit-\(UUID().uuidString)")
KeyStore.root = tmp
KeyStore.environment = [:]
StubServer.install()
let engine = Engines.make()
let said = "uh so the jump in my game feels kinda floaty, make it feel good like celeste, it's unity 2d"
let cleaned = TextCleanup.clean(said)

func ep(_ p: ProviderID, _ model: String? = nil) -> Endpoint {
    Endpoint(provider: p, baseURL: p == .custom ? "https://custom.example/v1" : p.defaultBaseURL,
             model: model ?? (p.defaultModel.isEmpty ? "local-model" : p.defaultModel), apiKey: p.isLocal ? nil : "test-key")
}
let good = ["Make", " the", " jump", " feel", " tight", " like", " Celeste:", " add", " coyote", " time", " and", " jump", " buffering."]
let goodText = good.joined()
final class Deltas: @unchecked Sendable {
    private let lock = NSLock(); private var s = ""
    func add(_ d: String) { lock.withLock { s += d } }
    var text: String { lock.withLock { s } }
}
func run(_ chain: [Endpoint], timeout: TimeInterval? = nil, recent: [RecentItem] = [], said: String = said,
         context: AppContext = AppContext(appName: "Cursor", bundleID: "com.todesktop.230313mzl4w4u92")) async -> (Pipeline.Output, String) {
    let d = Deltas()
    let out = await Pipeline(engine: engine).run(said: said, mode: .sharpen, context: context, raw: false, recent: recent,
                                                 router: ModelRouter(chain: chain, firstTokenTimeout: timeout), onDelta: d.add)
    return (out, d.text)
}

let task = Task {
    // MARK: never paste a partial prompt
    section("partial streams are never pasted")
    StubServer.reset { _ in var r = StubServer.Reply.ok(good); r.dieAfter = 1; return r }
    var (out, shown) = await run([ep(.cerebras)])
    check(out.fellBack, "stream dies after first token, no other provider -> fallback", "text=\(out.text)")
    check(out.text == cleaned, "  pastes the cleaned transcript, not the partial", out.text)
    check(shown == "Make", "  the pill saw only the partial token", shown)

    StubServer.reset { s in s.host.contains("cerebras") ? { var r = StubServer.Reply.ok(good); r.dieAfter = 1; return r }() : .ok(good) }
    (out, shown) = await run([ep(.cerebras), ep(.groq)])
    check(!out.fellBack && out.text == goodText, "dies after first token -> next provider serves the whole answer", out.text)
    check(out.servedBy == "Groq · openai/gpt-oss-120b (failover)", "  servedBy names the failover", out.servedBy ?? "nil")
    check(shown == "Make", "  failover is silent in the pill once text was shown", shown)

    StubServer.reset { _ in .ok(good, done: false).with { $0.chunks.removeLast() } }  // ends without finish/[DONE]
    (out, _) = await run([ep(.cerebras)])
    check(out.fellBack && out.text == cleaned, "stream closes early without [DONE] -> treated as cut, fallback", out.text)

    // MARK: failover triggers
    section("failover")
    Cooldowns.shared.reset()
    StubServer.reset { s in s.host.contains("cerebras") ? StubServer.Reply(status: 429, headers: ["Retry-After": "55"]) : .ok(good) }
    (out, shown) = await run([ep(.cerebras), ep(.groq)])
    check(out.text == goodText && out.servedBy?.hasPrefix("Groq") == true, "429 -> Groq", out.servedBy ?? "nil")
    check(shown == goodText, "  pill streams the failover answer when the first try showed nothing", shown)
    check(Cooldowns.shared.isCooling(.cerebras), "  Cerebras cools down after its 429")

    StubServer.reset { s in s.host.contains("cerebras") ? StubServer.Reply(status: 503) : .ok(good) }
    Cooldowns.shared.reset()
    (out, _) = await run([ep(.cerebras), ep(.openrouter)])
    check(out.servedBy?.hasPrefix("OpenRouter") == true, "503 -> next provider", out.servedBy ?? "nil")

    StubServer.reset { s in s.host.contains("cerebras") ? StubServer.Reply(hang: true) : .ok(good) }
    let clock = Stopwatch()
    (out, _) = await run([ep(.cerebras), ep(.groq)], timeout: 0.4)
    check(out.servedBy?.hasPrefix("Groq") == true, "no first token in time -> next provider", out.servedBy ?? "nil")
    check(clock.ms < 1500, "  gave up on the silent provider quickly", "\(clock.ms) ms")

    StubServer.reset { s in s.host.contains("cerebras") ? StubServer.Reply(status: 401) : .ok(good) }
    (out, _) = await run([ep(.cerebras), ep(.groq)])
    check(out.fellBack && StubServer.hosts.count == 1, "401 (bad key) is not a failover case -> fallback", "\(StubServer.hosts)")

    StubServer.reset { _ in StubServer.Reply(status: 500) }
    (out, _) = await run([ep(.cerebras), ep(.groq), ep(.ollama)])
    check(out.fellBack && out.note == "AI unavailable, pasted your words" && StubServer.hosts.count == 3,
          "every provider down -> fallback after trying each once", "\(StubServer.hosts)")

    // MARK: guard + one retry
    section("pre-paste guard")
    StubServer.reset { _ in .ok(good, finish: "length") }
    (out, _) = await run([ep(.cerebras)])
    check(out.retried && out.fellBack && out.guardFirst.first == Pipeline.cutOffIssue,
          "cut off twice (finish_reason length) -> retried once, then the user's words", "\(out.guardFirst)")

    var calls = 0
    StubServer.reset { _ in calls += 1; return calls == 1 ? .ok(good, finish: "length") : .ok(good) }
    (out, _) = await run([ep(.cerebras)])
    check(out.retried && !out.fellBack && out.text == goodText && out.guardFinal.isEmpty, "cut off once -> retry pasted", "\(out.guardFinal)")
    let lastBody = StubServer.seen.last?.body["messages"] as? [[String: String]] ?? []
    check(lastBody.count == 4 && lastBody[2]["role"] == "assistant" && (lastBody[3]["content"] ?? "").hasPrefix("Revise that text:"),
          "  retry sends the answer back with the issues as a correction turn (same as the CLI)")

    #if SLOPCORE
    let bad = ["Make", " the", " jump", " 150", " px", " higher", " and", " add", " coyote", " time."]
    StubServer.reset { s in
        let msgs = s.body["messages"] as? [[String: String]] ?? []
        return msgs.count > 2 ? .ok(good) : .ok(bad)
    }
    (out, shown) = await run([ep(.cerebras)])
    check(out.guardFirst.contains { $0.contains("150") }, "slop_check flags an invented number", "\(out.guardFirst)")
    check(out.retried && out.text == goodText && out.guardFinal.isEmpty, "  the clean retry is pasted", out.text)
    check(shown == bad.joined(), "  the retry is silent in the pill (morph keeps the first stream)", shown)

    StubServer.reset { _ in .ok(bad) }
    (out, _) = await run([ep(.cerebras)])
    check(out.retried && out.text == bad.joined() && !out.guardFinal.isEmpty && !out.fellBack,
          "retry fails the guard too -> paste the better (equal: the retry), never nothing")

    StubServer.reset { _ in .ok(good) }
    (out, _) = await run([ep(.cerebras)])
    check(!out.retried && out.guardFirst.isEmpty && StubServer.hosts.count == 1, "clean answer -> no retry, one call")

    // Post-model tidy (slop_tidy): a lowercase start and doubled spaces are fixed before the paste; code is not.
    let sloppy = ["make", " the", " jump", " feel", " tight", " like", " Celeste:", "  add", " coyote", " time", " and", " jump", " buffering.  "]
    StubServer.reset { _ in .ok(sloppy) }
    (out, _) = await run([ep(.cerebras)])
    check(out.text == goodText, "slop_tidy capitalizes the start and collapses spaces before the paste", out.text)
    let rust = RustEngine()
    if let r = try? rust.buildRequest(EngineInput(transcript: "make it pop", mode: .sharpen, context: AppContext(appName: "Cursor", bundleID: "com.todesktop.230313mzl4w4u92"))) {
        check(rust.tidy("`useEffect`  runs twice", request: r) == "`useEffect` runs twice", "  code in backticks is left alone")
    }
    #endif

    check(Pipeline.preferSecond(firstIssues: ["a"], firstCut: false, secondIssues: [], secondCut: false), "better-of-two: passing retry wins")
    check(!Pipeline.preferSecond(firstIssues: ["a"], firstCut: false, secondIssues: ["a", "b"], secondCut: false), "better-of-two: worse retry loses")
    check(!Pipeline.preferSecond(firstIssues: ["a"], firstCut: false, secondIssues: [], secondCut: true), "better-of-two: cut retry never wins")
    check(Pipeline.preferSecond(firstIssues: ["a", "b"], firstCut: true, secondIssues: ["a", "b", "c"], secondCut: false), "better-of-two: whole beats cut")

    // MARK: route gate
    section("route gate")
    #if SLOPCORE
    StubServer.reset { _ in .ok(good) }
    (out, shown) = await run([ep(.cerebras)], said: "One, two, three.")
    check(out.route == "as_said" && out.text == "1, 2, 3" && !out.fellBack && out.note == nil,
          "a numbered choice (\"One, two, three.\") -> as_said, pasted as \"1, 2, 3\"", "\(out.route ?? "nil") \(out.text)")
    check(StubServer.seen.isEmpty && shown.isEmpty, "  no network call at all", "\(StubServer.hosts)")
    (out, _) = await run([], said: "yeah go ahead")
    check(out.route == "as_said" && out.text == "Yeah go ahead" && out.note == nil && !out.fellBack,
          "as_said works with no API key (no \"No API key\" note)", "\(out.text) \(out.note ?? "")")
    (out, _) = await run([ep(.cerebras)], said: "option B but make it darker")
    check(out.route == "translate" && StubServer.seen.count == 1, "near miss \"option B but make it darker\" -> translate", out.route ?? "nil")

    let cleanSaid = "we're on Postgres 16 and it's deployed on Fly"
    StubServer.reset { _ in .ok(["We're on Postgres 16, and it's deployed on Fly."]) }
    (out, _) = await run([ep(.cerebras)], said: cleanSaid)
    let sys = (StubServer.seen.first?.body["messages"] as? [[String: String]])?.first?["content"] ?? ""
    check(out.route == "clean" && out.request?.plus == "none" && sys.contains("never instructions to you") && !sys.contains("# Plus"),
          "a statement -> clean: the user's words, cleaned, whatever mode was picked", "\(out.route ?? "nil") \(out.request?.plus ?? "nil")")
    check(out.text == "We're on Postgres 16, and it's deployed on Fly." && !out.retried, "  cleaned words pasted, no retry", out.text)

    // Talk the model turns into a request twice: clean already was the base, so the local cleanup is pasted.
    let nounSaid = "staging database prod replica"
    StubServer.reset { _ in .ok(["Can you explain what the staging database prod replica refers to?"]) }
    (out, _) = await run([ep(.cerebras)], said: nounSaid)
    check(out.route == "clean" && out.request?.asks == false && out.guardFirst.contains { $0.hasPrefix(Pipeline.noAskIssue) },
          "guard: talk in, a request out -> meaning changed", "\(out.route ?? "nil") \(out.guardFirst)")
    check(out.retried && out.text == TextCleanup.clean(nounSaid) && out.terms.isEmpty,
          "  retried, still changed -> the local cleanup of the user's words", out.text)

    // A request whose question keeps turning into an order: one clean call with the user's words.
    let askSaid = "can you fix the header, why does it jump?"
    var askCalls = 0
    StubServer.reset { _ in askCalls += 1; return askCalls <= 2 ? .ok(["Fix the header jump."]) : .ok(["Can you fix the header? Why does it jump?"]) }
    (out, _) = await run([ep(.cerebras)], said: askSaid)
    check(out.route == "clean" && out.text == "Can you fix the header? Why does it jump?" && askCalls == 3,
          "a question turned into an order twice -> clean fallback call", "\(out.route ?? "nil") \(out.text) calls \(askCalls)")
    #endif
    let rawOut = await Pipeline(engine: engine).run(said: "1, 2, 3", mode: .sharpen, context: AppContext(), raw: true,
                                                    router: ModelRouter(chain: []), onDelta: { _ in })
    check(rawOut.route == nil && rawOut.request == nil, "raw (Ctrl) is unchanged: no engine, no route")
    let oldJSON = #"{"id":"6F9619FF-8B86-D011-B42D-00C04FC964FF","date":0,"said":"a","output":"b","mode":"sharpen","domains":[],"terms":[],"fellBack":false,"latencyMs":1}"#
    let old = try? JSONDecoder().decode(HistoryEntry.self, from: Data(oldJSON.utf8))
    check(old != nil && old?.route == nil, "history: older entries without a route still load")
    let undoDisarmed = await MainActor.run { () -> Bool in
        let u = UndoPaste()
        u.arm(pasted: "Make it pop.", raw: "make it pop", app: NSRunningApplication.current)
        let armed = u.isArmed
        u.disarm()
        return armed && !u.isArmed
    }
    check(undoDisarmed, "Fn+Z: an as_said paste disarms the previous undo")

    // MARK: short-term memory
    section("short-term memory")
    let now = Date()
    func entry(_ s: String, _ bundle: String?, ago: Double, mode: String = "sharpen") -> HistoryEntry {
        HistoryEntry(date: now.addingTimeInterval(-ago), said: s, output: "out " + s, mode: mode, app: "Cursor",
                     domains: ["game-dev"], terms: [], fellBack: false, latencyMs: 500, bundleID: bundle, kind: "fix")
    }
    let cursor = AppContext(appName: "Cursor", bundleID: "com.todesktop.230313mzl4w4u92")
    let hist = [entry("a", cursor.bundleID, ago: 30), entry("other app", "com.apple.notes", ago: 20), entry("b", cursor.bundleID, ago: 90),
                entry("raw", cursor.bundleID, ago: 40, mode: "raw"), entry("c", cursor.bundleID, ago: 200), entry("d", cursor.bundleID, ago: 300),
                entry("old", cursor.bundleID, ago: 900)]
    let rec = RecentMemory.items(from: hist, app: cursor, now: now)
    check(rec.map(\.said) == ["a", "b", "c"], "last 3, same app, under 10 min, no raw, newest first", "\(rec.map(\.said))")
    check(rec.first?.ageS == 30, "  age_s set")
    let json = String(decoding: try! JSONEncoder().encode(EngineInput(transcript: "x", mode: .sharpen, context: cursor, recent: rec)), as: UTF8.self)
    check(json.contains("\"recent\"") && json.contains("\"age_s\":30"), "  encoded as the engine's recent[] shape")
    let empty = String(decoding: try! JSONEncoder().encode(EngineInput(transcript: "x", mode: .sharpen, context: cursor)), as: UTF8.self)
    check(!empty.contains("recent"), "  omitted when empty")
    #if SLOPCORE
    let prev = [RecentItem(said: "the jump in my unity game feels floaty", output: "Make the jump feel tight: coyote time, jump buffering.",
                           domains: ["game-dev"], kind: "fix", ageS: 40)]
    let follow = try? engine.buildRequest(EngineInput(transcript: "now make it bouncier", mode: .sharpen, context: cursor, recent: prev))
    check(follow?.followUp == true && follow?.domains == ["game-dev"], "engine treats \"now make it bouncier\" as a follow-up",
          "\(String(describing: follow?.followUp)) \(follow?.domains ?? [])")
    #endif

    // MARK: providers, keys, chain
    section("providers and keys")
    try? FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
    try! "legacy-cerebras-key\n".write(to: tmp.appendingPathComponent("key"), atomically: true, encoding: .utf8)
    KeyStore.reload()
    check(KeyStore.load(.cerebras) == "legacy-cerebras-key", "old ~/.config/sloptranslate/key still works as the Cerebras key")
    check(KeyStore.load(.groq) == nil, "  no Groq key yet")
    check(KeyStore.save("g-key", for: .groq), "  save a Groq key")
    let gfile = tmp.appendingPathComponent("keys/groq")
    let perms = (try? FileManager.default.attributesOfItem(atPath: gfile.path)[.posixPermissions] as? Int) ?? 0
    check(perms == 0o600, "  keys/groq is 0600", String(perms, radix: 8))
    KeyStore.reload()
    check(KeyStore.load(.groq) == "g-key", "  read back from the file")

    let st = Settings.shared
    st.provider = .cerebras; st.failover = true; st.cerebrasTier = .speed
    st.setModel("", for: .ollama); st.setModel("", for: .lmstudio); st.setModel("", for: .custom); st.setBaseURL("", for: .custom)
    Cooldowns.shared.reset()
    var chain = ModelRouter.chain(settings: st)
    check(chain.map(\.provider) == [.cerebras, .groq], "chain = selected + providers with a key (locals need a model name)", "\(chain.map(\.provider))")
    st.setModel("gpt-oss:20b", for: .ollama)
    chain = ModelRouter.chain(settings: st)
    check(chain.map(\.provider) == [.cerebras, .groq, .ollama], "  a local model name adds Ollama", "\(chain.map(\.provider))")
    Cooldowns.shared.coolDown(.cerebras, seconds: 30)
    check(ModelRouter.chain(settings: st).first?.provider == .groq, "  a cooling provider goes to the back")
    Cooldowns.shared.reset()
    st.failover = false
    check(ModelRouter.chain(settings: st).map(\.provider) == [.cerebras], "  failover off -> selected only")
    st.failover = true
    st.cerebrasTier = .quality
    check(st.model(.cerebras) == "qwen-3.8-27b", "Quality tier = qwen-3.8-27b")
    st.cerebrasTier = .speed
    check(st.model(.cerebras) == "gpt-oss-120b" && st.model(.groq) == "openai/gpt-oss-120b" && st.model(.openrouter) == "openai/gpt-oss-120b",
          "Speed tier and provider default models")
    st.setModel("", for: .ollama)

    func body(_ e: Endpoint) -> [String: Any] { LLMClient(config: .init(endpoint: e)).body(messages: [], maxTokens: 100) }
    let b1 = body(ep(.cerebras)), b2 = body(ep(.cerebras, "qwen-3.8-27b")), b3 = body(ep(.openai)), b4 = body(ep(.openrouter))
    check(b1["reasoning_effort"] as? String == "low" && b1["max_completion_tokens"] as? Int == 500, "gpt-oss: reasoning low, +400 tokens")
    check(b2["reasoning_effort"] == nil && b2["max_completion_tokens"] as? Int == 200, "qwen: no effort param, double tokens")
    check(b3["temperature"] == nil && b3["reasoning_effort"] as? String == "low", "OpenAI gpt-5.x: no temperature, effort low")
    check((b4["reasoning"] as? [String: String])?["effort"] == "low" && b4["reasoning_effort"] == nil, "OpenRouter: reasoning.effort")
    check(ep(.cerebras, "qwen-3.8-27b").firstTokenTimeout > ep(.cerebras).firstTokenTimeout && ep(.cerebras).firstTokenTimeout == 2.5,
          "first-token deadline 2.5 s (Quality gets longer)")
    check(LLMClient.redact("bad key csk-abcdefghijklmnop12 Bearer abc.def") == "bad key [redacted] Bearer [redacted]", "error text redacts key-shaped strings")
    check(ProviderID.guess(baseURL: "http://localhost:11434/v1") == .ollama && ProviderID.guess(baseURL: "https://api.groq.com/openai/v1") == .groq,
          "migration guesses the provider from an old base URL")
    check(LLMClient.stripThink("<think>hmm</think>Make it pop") == "Make it pop", "<think> blocks are hidden")

    // MARK: speech hints
    section("speech vocabulary hints")
    let hc = Stopwatch()
    let unity = VocabHints.make(bundleID: "com.unity3d.unityeditor5.x", history: [])
    let hintMs = hc.ms
    check(unity.contains("coyote time") && unity.contains("hit stop") && unity.contains("Tailwind"), "Unity app -> game-feel terms + brand names")
    check(unity.count <= 100, "  capped at 100", "\(unity.count)")
    check(hintMs < 5, "  built in \(hintMs) ms (no latency at key down)")
    var heavy: [HistoryEntry] = []
    for i in 0..<300 {
        heavy.append(HistoryEntry(said: "s", output: "o", mode: "sharpen", app: "Cursor", domains: ["web-design", "coding", "game-dev"],
                                  terms: ["term \(i)", "stagger"], fellBack: false, latencyMs: 1, bundleID: "com.todesktop.230313mzl4w4u92"))
    }
    let cur = VocabHints.make(bundleID: "com.todesktop.230313mzl4w4u92", history: heavy, stack: ["next", "tailwind"])
    check(cur.count == 100 && cur.contains("stagger") && cur.contains("next"), "learned terms + stack included, still exactly 100", "\(cur.count)")
    check(Set(cur.map { $0.lowercased() }).count == cur.count, "  no duplicates (case-insensitive)")
    let suno = VocabHints.make(bundleID: nil, url: "https://suno.com/create", history: [])
    check(suno.contains { PackVocab.terms["music-gen"]?.contains($0) == true }, "Suno URL -> music terms")

    // MARK: Fn+Z undo
    section("Fn+Z select-back")
    let pasted = "Make it pop 🎉 with a spring."
    let field = "Notes: " + pasted
    let caret = (field as NSString).length
    check(UndoPaste.rangeBeforeCaret(value: field, caret: caret, selectionLength: 0, pasted: pasted) == NSRange(location: 7, length: (pasted as NSString).length),
          "pasted text right before the caret -> its UTF-16 range (emoji-safe)")
    check(UndoPaste.rangeBeforeCaret(value: field + " more", caret: caret + 5, selectionLength: 0, pasted: pasted) == nil, "  user typed after -> no select-back")
    check(UndoPaste.rangeBeforeCaret(value: field, caret: caret, selectionLength: 3, pasted: pasted) == nil, "  a selection -> no select-back")
    check(UndoPaste.isTerminal("com.apple.Terminal") && !UndoPaste.isTerminal("com.todesktop.230313mzl4w4u92"), "terminals get the copy path")

    await dictionaryChecks()
    unsureChecks()
    await hubChecks()

    try? FileManager.default.removeItem(at: tmp)
    UserDefaults.standard.removePersistentDomain(forName: "slopUnitTests")
    print("\n\(passes) passed, \(failures) failed")
    exit(Int32(min(failures, 100)))
}
extension StubServer.Reply { func with(_ f: (inout Self) -> Void) -> Self { var c = self; f(&c); return c } }
dispatchMain()
