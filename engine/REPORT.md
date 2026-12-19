# slopTranslate engine: report

## What exists
- `engine/` Cargo workspace (edition 2021, deps: serde, serde_json, ureq 3 with rustls only).
  - `slopcore/`: lib, crate-type `staticlib` + `rlib`. Pure, synchronous, no network.
    - `src/pack.rs`: pack parser (frontmatter + `##` sections, vibe dictionary, `###` examples), `PackSet` (embedded + user overrides).
    - `src/router.rs`: domain scoring (word-boundary, case-insensitive) and target picking by bundle id / URL host+path.
    - `src/lib.rs`: prompt assembly, terms-added, JSON entry points, pack cache. `src/ffi.rs`: C ABI with `catch_unwind`.
    - `build.rs` embeds every `packs/**/*.md` via `include_str!` (rebuilds when a pack changes).
    - `src/tests.rs`: 11 tests (parsing, word boundaries, routing, targets, system-prompt stability, modes/errors, 2k selection cap, terms, FFI round trip incl. NULL, user override, <5 ms timing).
  - `include/slopcore.h`: hand-written header, documents the input/output JSON.
  - `slop/`: CLI binary (`slop`, `slop eval`). `slop --help` lists every option.
- `packs/`: `_core.md` (constitution), domains `game-dev.md` (21 dictionary lines), `web-design.md` (20), `coding.md` (20), targets `targets/{coding-agent,chat,image,video,music}.md`.
- `evals/cases.jsonl`: 15 spoken cases (web x3, game x3, coding x3, image x2, video, music, writing x2; 1 literal, 1 expand, 1 Spanish, 1 with code selection, 1 dictated Slack note).

## Build / run
```sh
cd engine
~/.claude/scripts/heavy-lock.sh cargo test -q
~/.claude/scripts/heavy-lock.sh cargo build --release     # target/release/slop, target/release/libslopcore.a
echo "make the jump less floaty" | target/release/slop      # in a terminal: auto-detects terminal app + project stack
target/release/slop --app cursor --stack next,tailwind "the hero looks cheap"
target/release/slop --dry-run --app midjourney "cozy cafe at night"   # prints the built request, no API call
target/release/slop eval ../evals/cases.jsonl --out ../evals/results.md --delay 4000
```
Key: `SLOP_API_KEY` or `~/.config/sloptranslate/key` (never printed). Env `SLOP_MODEL`, `SLOP_BASE_URL`, `SLOPTRANSLATE_PACKS_DIR` (override dir; default `~/.config/sloptranslate/packs`).
Swift link: `libslopcore.a` + `include/slopcore.h` (17 MB unstripped static lib; the linker drops the unused parts).

## Pack format (for the pack writers)
Frontmatter: `id`, `kind: domain|target|core`, `name`, `triggers: [..]`, `apps: [..]`; targets also `apps_if_coding: [..]`, `default: true`.
- Trigger weights: single word 1, a 2-word phrase 2, 3+ words 2.5, `word!` = unambiguous word, weight 2 (`godot!`, `tailwind!`). Repeats are deduped.
  Multi-word vague phrases in the dictionary (`"feels floaty"`) also score 1 each. Window title counts 0.5x, selected text 0.4x, a stack hint equal to a trigger 0.75x, a pack `apps` match +2.
- Routing: top domain needs >= 1.5 (one generic word like "slow" or "build" is not enough); a second domain needs >= 2.0 and >= half the top. Else `general` (core + target only).
- `apps` entries: bundle id (lowercase), host (`suno.com`, matches subdomains), host/path prefix (`labs.google/fx/tools/flow`), or `prefix*` (`com.jetbrains.*`). URL matches win over bundle ids; Claude/ChatGPT desktop go to coding-agent only with a coding hint (project root, stack hints, or the coding domain).
- Dictionary line: `- "vague" / "other vague" -> term one, term two (note), term three`. Text in parentheses is ignored for the terms flash.
- System prompt = core body + target `Prompt skeleton` and `Anti-slop` + each domain (sorted by id) dictionary, skeleton, anti-slop, first 2 examples + mode line. Nothing volatile, so it caches.

## Measured
- Engine: release build, cold (parse every pack + route + assemble) **0.37 ms**, warm full JSON path **0.085 ms**. Debug: 1.4 ms cold / 0.67 ms warm. Test `fast_enough_under_5ms` asserts < 5 ms. In the CLI, the engine shows 0.1-1.5 ms including process cold start.
- Cerebras gpt-oss-120b, reasoning low, streaming, final eval of 15 cases with the final packs: **15/15 ok, median first token 405 ms, median total 436 ms**, worst total 613 ms (an earlier run: 390 / 455 ms, worst 788 ms). 3 cases hit a 429 and recovered through the retry; timing restarts per try. Single CLI calls: first token 0.46-0.6 s including the TLS handshake.
- Provider prompt caching works: 640-1792 of about 1,000-1,950 input tokens reported as cached on repeat (target, domains, mode).
- Eval output: `/Users/ansorjonjuraev/slopTranslate/evals/results.md` (final packs).

## Fixed along the way (each has a test or a re-run as evidence)
- A trigger listed twice scored twice (game request pulled in web-design): the parser now dedupes triggers (tested).
- One generic word routed domains (video to coding on "slow", Slack note to coding on "build"): threshold raised to 1.5, added `word!` strong words and dictionary phrases as triggers (tested).
- "general" routes flashed random terms: terms now come only from the routed packs (tested).
- The model echoed the app/bundle id: the bundle id is out of the user message, the app line says "never mention it", plus a core rule (re-run: gone).
- Video/music prompts copied the skeleton's `->` arrows and left empty tags: skeletons rewritten as prose order + "skip empty slots" (re-run: clean).
- Dictated Slack message became "Send Sam a Slack message...": core rule 13 now says output the message itself (re-run: "Hey Sam, the demo has been moved to Thursday at 3 PM...").
- Cerebras 429 (rate limit hit after 5 rapid calls): the client retries 429/503 up to 4x using Retry-After or 2/4/8/16 s backoff; `slop eval --delay ms`.

## Open issues
- The model still adds "e.g." numbers (hit stop 0.05 s, 5 px shake) despite rule 4 and the skeleton line. The real packs need sharper wording or explicit "numbers only if asked" examples.
- No image-gen, video-gen, music or writing domain packs yet, so those route to `general` (they still get the right target skeleton). The pack writers will add them; the format supports them as-is.
- Messaging apps (Slack, Messages, Mail) route to the `chat` target; a dedicated `message` target would be cleaner than core rule 13.
- Rate limit on this key: about 5 quick calls, then 429 with Retry-After ~55 s. That's fine for one user, but heavy eval runs need `--delay`. The app should keep one warm connection (the TLS handshake adds ~100-200 ms to the first call).
- The terms flash ranks the vague phrases the user actually said first, then longer terms. Single generic terms ("lighting") can still appear; consider a `flash: false` marker per term later.
- The header is hand-written (no cbindgen) to keep the build light; keep it in sync if the ABI changes.
