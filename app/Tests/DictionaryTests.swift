import Foundation

/// Personal dictionary: the store (dedupe, replace, remove, cap, persistence), the build request's
/// `context.dictionary`, speech hints, and the engine's slop_learn when it is linked.
@MainActor
func dictionaryChecks() {
    section("personal dictionary")
    let dir = FileManager.default.temporaryDirectory.appendingPathComponent("slop-dict-\(UUID().uuidString)")
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: dir) }
    let url = dir.appendingPathComponent("dictionary.json")
    let t0 = Date(timeIntervalSince1970: 1_800_000_000)

    let store = DictionaryStore(url: url)
    check(store.entries.isEmpty, "a new store starts empty")
    store.add(heard: "taxes", meant: "texts", source: .learned, date: t0)
    store.add(heard: "", meant: "Cerebras", source: .added, date: t0.addingTimeInterval(1))
    store.add(heard: "TAXES", meant: "texts", source: .learned, date: t0.addingTimeInterval(2))
    check(store.entries.count == 2, "same heard, any case -> one entry", "\(store.entries.map(\.key))")
    check(store.entries.last?.heard == "TAXES", "  the newer fix moves to the end (most recent)", "\(store.entries.map(\.heard))")
    store.add(heard: "taxes", meant: "taxis", source: .learned, date: t0.addingTimeInterval(3))
    check(store.entries.count == 2 && store.entries.last?.meant == "taxis", "a newer fix for the same heard replaces it",
          "\(store.entries.map(\.meant))")
    store.add(heard: "", meant: "cerebras", source: .added)
    check(store.entries.filter { $0.heard.isEmpty }.count == 1, "terms with no heard dedupe by meant (case-insensitive)")
    check(store.add(heard: "x", meant: "   ", source: .added) == nil && store.entries.count == 2, "an empty \"should be\" is not kept")
    check(store.add(heard: "Supabase", meant: "Supabase", source: .added)?.heard == "", "  heard == meant is stored as a plain term")
    check(store.terms.map(\.meant) == ["taxis", "cerebras", "Supabase"], "  order is oldest first", "\(store.terms.map(\.meant))")
    let cerebras = store.entries.first { $0.meant.lowercased() == "cerebras" }!
    store.remove(cerebras.id)
    check(!store.entries.contains { $0.id == cerebras.id } && store.entries.count == 2, "remove drops exactly that entry")
    check(store.terms == store.entries.map { DictionaryTerm(heard: $0.heard, meant: $0.meant) }, "engine terms are oldest first")
    check(store.hintWords.first == "Supabase", "  speech hint words are newest first", "\(store.hintWords)")

    store.flush()
    let reopened = DictionaryStore(url: url)
    check(reopened.entries.map(\.term) == store.entries.map(\.term) && reopened.entries.map(\.source) == store.entries.map(\.source)
          && reopened.entries.map(\.id) == store.entries.map(\.id), "persistence round trip (pairs, source, ids, order)",
          "\(reopened.entries.map(\.meant))")

    let big = DictionaryStore(url: dir.appendingPathComponent("big.json"))
    for i in 0..<(DictionaryStore.cap + 25) { big.add(heard: "w\(i)", meant: "word \(i)", source: .learned) }
    check(big.entries.count == DictionaryStore.cap, "capped at \(DictionaryStore.cap)", "\(big.entries.count)")
    check(big.entries.first?.heard == "w25" && big.entries.last?.heard == "w\(DictionaryStore.cap + 24)", "  the oldest are dropped first",
          "\(big.entries.first?.heard ?? "nil")")
    big.flush()
    check(DictionaryStore(url: dir.appendingPathComponent("big.json")).entries.count == DictionaryStore.cap, "  the cap survives a reload")

    // Learner core: each pair once per paste.
    let fixes = [DictionaryTerm(heard: "taxes", meant: "texts"), DictionaryTerm(heard: "taxes", meant: "texts"),
                 DictionaryTerm(heard: "a", meant: " ")]
    check(FixLearner.newFixes(fixes, known: []) == [DictionaryTerm(heard: "taxes", meant: "texts")], "learner keeps each new pair once")
    check(FixLearner.newFixes(fixes, known: [DictionaryTerm(heard: "taxes", meant: "texts")]).isEmpty, "  already learned from this paste -> nothing new")

    // The build request's context.
    var ctx = AppContext(appName: "Messages", bundleID: "com.apple.MobileSMS")
    let plain = String(decoding: try! JSONEncoder().encode(EngineInput(transcript: "hi", mode: .sharpen, context: ctx)), as: UTF8.self)
    check(!plain.contains("dictionary"), "no dictionary -> the key is omitted")
    ctx.dictionary = [DictionaryTerm(heard: "", meant: "Cerebras"), DictionaryTerm(heard: "taxes", meant: "texts")]
    let json = try! JSONSerialization.jsonObject(with: JSONEncoder().encode(EngineInput(transcript: "send the taxes", mode: .sharpen, context: ctx))) as! [String: Any]
    let dict = (json["context"] as? [String: Any])?["dictionary"] as? [[String: String]]
    check(dict == [["heard": "", "meant": "Cerebras"], ["heard": "taxes", "meant": "texts"]],
          "context JSON carries dictionary[] as heard/meant, oldest first", "\(String(describing: dict))")
    let req = try? engine.buildRequest(EngineInput(transcript: "send the taxes to mom", mode: .sharpen, context: ctx))
    check(req != nil, "  the engine accepts a request with a dictionary")
    #if SLOPCORE
    check(req.map { ($0.system + $0.user).contains("texts") } == true, "  the engine uses the matching fix (taxes -> texts) in the request",
          req?.user ?? "nil")
    #endif

    // Speech hints: dictionary words, newest first, inside the cap.
    let words = (0..<60).map { "Dictword\($0)" }
    let hints = VocabHints.make(bundleID: nil, history: [], dictionary: words)
    check(hints.contains("Dictword0") && hints.contains("Dictword39") && !hints.contains("Dictword40"),
          "speech hints take the newest \(VocabHints.dictionaryCap) dictionary words")
    check(hints.count <= VocabHints.cap, "  still capped at \(VocabHints.cap)", "\(hints.count)")

    #if SLOPCORE
    let learned = engine.learn(pasted: "Kenya make the header sticky", now: "Can you make the header sticky")
    check(learned == [DictionaryTerm(heard: "Kenya", meant: "Can you")], "slop_learn: Kenya -> Can you", "\(learned)")
    check(engine.learn(pasted: "make the header sticky", now: "make the header sticky").isEmpty, "  no change -> nothing learned")
    check(engine.canLearn, "  the Rust engine can learn")
    #else
    check(!engine.canLearn && engine.learn(pasted: "a", now: "b").isEmpty, "swift fallback learns nothing")
    #endif
}

/// Speech-to-text doubts: the pure diff from a best text plus alternatives to `Unsure` stretches, and `context.unsure`.
func unsureChecks() {
    section("speech-to-text doubts")
    let one = UnsureDiff.stretches(best: "this time at work so commit it", alternatives: ["this time it worked so commit it"])
    check(one == [Unsure(heard: "at work", also: ["it worked"])], "alternative differs -> heard \"at work\", also [\"it worked\"]", "\(one)")
    check(UnsureDiff.stretches(best: "This time, at work.", alternatives: ["this time at work"]).isEmpty,
          "  identical apart from case and punctuation -> nothing")
    check(UnsureDiff.stretches(best: "make the header sticky", alternatives: ["make the header sticky", "make the header sticky"]).isEmpty,
          "  identical alternatives -> nothing")
    check(UnsureDiff.stretches(best: "please open the big red file now", alternatives: ["please close a small blue folder now"]).isEmpty,
          "  a stretch longer than 3 words -> nothing")
    let two = UnsureDiff.stretches(best: "send the taxes to Kenya", alternatives: ["send the texts to Kenya", "send the taxis to Kenya",
                                                                               "send the tax is to Kenya", "send the TEXTS to Kenya"])
    check(two == [Unsure(heard: "taxes", also: ["texts", "taxis"])], "  alternatives for one stretch dedupe, max 2", "\(two)")
    let low = UnsureDiff.stretches(best: "deploy it to versel today", alternatives: [], confidences: [0.9, 0.9, 0.8, 0.3, 0.95])
    check(low == [Unsure(heard: "versel", also: [])], "a word below 0.5 confidence -> a stretch with no alternatives", "\(low)")
    let conf = UnsureDiff.wordConfidences(best: "deploy it to versel", runs: [("deploy ", 0.9), ("it ", 0.9), ("to ", 0.8), ("versel", 0.2)])
    check(conf == [0.9, 0.9, 0.8, 0.2], "  per-run confidence maps onto words", "\(conf)")
    let many = (0..<9).map { Unsure(heard: "w\($0)", also: $0 % 2 == 0 ? [] : ["x\($0)"]) } + [Unsure(heard: "W1", also: ["y"])]
    let capped = UnsureDiff.limit(many)
    check(capped.count == UnsureDiff.maxPerTranscript && capped.prefix(4).allSatisfy { !$0.also.isEmpty }
          && capped.filter { $0.heard.lowercased() == "w1" }.count == 1, "at most 6 per transcript, alternatives first, deduped", "\(capped)")

    var ctx = AppContext(appName: "Cursor")
    ctx.unsure = [Unsure(heard: "at work", also: ["it worked"])]
    let json = try! JSONSerialization.jsonObject(with: JSONEncoder().encode(EngineInput(transcript: "this time at work so commit it",
                                                                                         mode: .sharpen, context: ctx))) as! [String: Any]
    let u = (json["context"] as? [String: Any])?["unsure"] as? [[String: Any]]
    check(u?.first?["heard"] as? String == "at work" && u?.first?["also"] as? [String] == ["it worked"], "context JSON carries unsure[]",
          "\(String(describing: u))")
    #if SLOPCORE
    let req = try? engine.buildRequest(EngineInput(transcript: "this time at work so commit it", mode: .sharpen, context: ctx))
    check(req.map { ($0.system + $0.user).contains("it worked") } == true, "  the engine tells the model what it was unsure of", req?.user ?? "nil")
    #endif
}
