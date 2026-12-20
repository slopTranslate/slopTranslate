import Foundation

/// `make engine-test`: Engine sources + slopcore only, no app.
@main
enum EngineTests {
    static var failures = 0

    static func expect(_ ok: Bool, _ what: String) {
        print(ok ? "ok   \(what)" : "FAIL \(what)")
        if !ok { failures += 1 }
    }

    static func main() {
        expect(TextCleanup.clean("error in the build") == "Error in the build.", "filler regex keeps 'error'")
        expect(TextCleanup.clean("umbrella stand") == "Umbrella stand.", "filler regex keeps 'umbrella'")
        expect(TextCleanup.clean("uh so the jump um feels floaty") == "The jump feels floaty.", "fillers and leading 'so' dropped")
        expect(TextCleanup.clean("you know, like, ship it") == "Ship it.", "phrase fillers dropped")
        expect(TextCleanup.clean("  um  ") == "", "filler-only text is empty")
        expect(TextCleanup.clean("done?") == "Done?", "existing final punctuation kept")

        let engine = PromptEngine()
        let ctx = AppContext(appName: "Cursor", bundleID: "com.todesktop.230313mzl4w4u92")
        do {
            let req = try engine.buildRequest(EngineInput(
                transcript: "the jump in my unity game feels floaty", mode: .sharpen, context: ctx))
            expect(req.domains.contains("game-dev"), "routes to game-dev")
            expect(req.target == "coding-agent", "Cursor targets coding-agent")
            expect(!req.system.isEmpty && req.user.contains("floaty") && (req.maxTokens ?? 0) > 0, "request is complete")
        } catch {
            expect(false, "buildRequest threw \(error)")
        }
        do {
            _ = try engine.buildRequest(EngineInput(transcript: "   ", mode: .literal, context: AppContext()))
            expect(false, "empty transcript throws")
        } catch let e as EngineError {
            expect(!e.message.isEmpty, "empty transcript throws engine error: \(e.message)")
        } catch {
            expect(false, "empty transcript threw \(error)")
        }
        let terms = engine.termsAdded(said: "make the jump feel good",
                                      output: "Add coyote time and jump buffering.", domains: ["game-dev"])
        expect(terms.contains("coyote time"), "terms added: \(terms)")
        expect(engine.termsAdded(said: "x", output: "x", domains: []).isEmpty, "no terms for general")

        print(failures == 0 ? "all engine tests passed" : "\(failures) failed")
        exit(failures == 0 ? 0 : 1)
    }
}
