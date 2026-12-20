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

---

# v2 (2026-12-20): brief, not spec

Founder bar: intent in one clear line, the one to three expert words that change the outcome, the reference as real traits, the edges. Plain English. Plus two founder overrides mid-build: **name the what, never the how** (we don't see the code), and **know more than the user** (hedged words like "like morph or something" are category hints, and options are picked per subject).

## What changed
**Engine (`slopcore`)**
- `intent.rs` (new): rule-based request kind `fix | create | question | message | agent` (the model is the final judge: the last lines say "detected", plus a one-line shape reminder for that kind). Also: precision ask ("tune", "exact", "values", "numbers", "how much"...), new-build and look-given detection, anti-slop tier, hedged words ("like morph or something" -> `["morph"]`), and follow-up detection for short-term memory.
- Number-free and code-free injection: dictionary rows are injected as terms only. Parentheticals with digits, numeric tokens and their units, and any implementation-level term (camelCase, snake_case, `foo()`, `A:B`, CSS property names) are stripped. Numbers stay only when the transcript asks for precision.
- Subject-aware rows: `- "premium" [fintech, dashboard, ...] -> ...`. A tagged row is injected only when a keyword appears in the transcript, window title, URL, stack, project root or the head of the selection. `[default]` rows fill in when no subject variant of the same want matched. Same vague ask, different contexts, different menus (unit-tested: no term shared by the fintech, game and portfolio menus).
- Anti-slop is tiered. (a) Explicit ("not AI slop", "generic", "template") gets 2-4 named patterns. (b) A new creative build with the look left open gets one short line naming 2-3 defaults, behind the input flag `anti_slop_open_builds` (default true). (c) Everything else gets nothing, and the pack's avoid list isn't even injected.
- Short-term memory: input `recent: [{said, output, domains, kind, age_s}]` (ignored after 600 s). A follow-up ("now make it bouncier", "the other one", pronoun-only) keeps the previous domains and kind and adds a `<previous>` block to the user message.
- `guard.rs` (new), `slop_check` C ABI. A pure pre-paste check, about 20 µs per call. It checks that said facts survive (numbers, file names, `code`, quoted text), flags numbers the user didn't say (outside code, except aspect ratios, versions on fixes, and precision asks), API/method/CSS names not in the said text or selection, section labels and headings, "e.g." asides, persona lines and preambles, and length by kind and mode (an ask under 8 words gets at most 3 sentences). Each issue is phrased as a correction.
- `score.rs` (new), `slop_score` C ABI: `{score 0-100, fillers{phrase: n}, removed_words, spans[{start,end,kind}]}` with **char** offsets. Kinds: filler, restart, repeat, audience, swear, hype, vague (half weight). "like" counts as filler only when it isn't a verb or comparison. 44 on the xQc-style sword line, 0 on a clean sentence.
- New BuildOutput fields: `kind`, `precision`, `anti_slop`, `follow_up`, `hedged`. The system prompt keeps a stable, cacheable prefix. All per-request switches sit in a final `# This request` block.
- Tests: 18 (was 11). New: number- and code-free injection, kinds, anti-slop tiers and flag, guard (including FFI and <1 ms), memory, per-subject variety, hedges, slop score (7 transcripts, char offsets, FFI, <1 ms).

**CLI (`slop`)**
- The guard runs after every translation. On failure there is one retry, with the issues sent as a correction turn after the model's answer (`--no-guard` turns this off). Output is printed after the check, which is what the app should do before pasting.
- `slop check` (JSON lines in, `{ok, issues}` out) and `slop score <text>`.
- `slop eval --html page.html --models a,b:medium,...` writes a black-and-white side-by-side page: said, context, kind, domains, prompt per model, chars, timings, retry time, terms, guard result, plus a per-model summary. Eval cases may set `"after": true` to send the previous case's result as `recent`.
- Models: `name:effort` picks the reasoning effort. Models without reasoning control omit the parameter and get double `max_tokens`. Reasoning deltas (`reasoning`, `reasoning_content`) are ignored, and `<think>` blocks inside content are hidden. If only reasoning came back, the error says so.

**Packs** (all rewritten in the brief voice; dictionaries reorganized by want)
- `_core.md`: what we know and don't (what, not how; symptoms, not theories), know more than the user (hedges, subject, a vocabulary menu, directions first when unclear), plain writing rules, keep-what-they-said, shape by kind, modes.
- Domains: web-design, native-ui, game-dev, roblox, coding (symptom vocabulary, no candidate causes), image-gen, video-gen, music-gen, writing, and the new **agents** (parallel subagents, plan first, no check-ins, progress updates, worktrees, verify, effort). Injected size per domain: web 1,182 tok, game 778, native 744, music 567, image 559, video 527, roblox 650, coding 647, agents 633, writing 455.
- Targets: coding-agent, chat, image (Midjourney/Flux/Ideogram/Imagen/Nano Banana/GPT Image), video (Veo in Flow, Kling, Runway, Hailuo, Seedance; no Sora), music (Suno v6.1, Udio, ElevenLabs Music).
- The v1 packs are backed up at `/tmp/claude-501/s/060021524849/scratchpad/packs-v1-backup` (scratch, not durable).

## Verified
- `cargo test`: 18 passed. `cargo build --release`: clean. Both were run through `~/.claude/scripts/heavy-lock.sh`.
- Real eval, 22 cases (12 old A/B plus 10 new: the orchestration quote, "not AI slop", a new landing page, a memory pair, a question, "smoother morph", and a three-context variety group). Four model configs ran side by side: **`evals/ab-v2.html`** (black and white, open in a browser), with the same data in `evals/ab-v2.md`. 88 calls, 0 errors.
- I read every output against the bar, in two tuning rounds. Round 1 was gpt-oss low only, then the fixes: hedge hints, a per-kind shape line, root-cause talk only for real bugs, "what stays" only for things that exist, talk to the tool as "you", no "e.g.", plus kind and anti-slop detection fixes. Round 2 is the bake-off.

## Before / after (gpt-oss-120b, reasoning low)
| | before (v1 packs, 2026-12-19 A/B) | after (v2) |
|---|---|---|
| median chars, same 12 cases | 407 | **227** |
| median chars, all 22 cases | - | 313 |
| outputs failing the v2 guard | **8/12 (67%)**: invented numbers in 6, code names in 3, too long in 2 | **0/22** first pass in round 2. After the voice rule was added, a 4-case rerun caught 2/4 voice slips ("Ask you to...", "Let the agent choose"). Both were fixed by the one retry. |
| numbers not said | 6/12 | 0/22 |

## Model bake-off (same 22 cases, guard + one retry, `--delay 4000`)
| model | median chars | first token | total | total incl. retry (p90) | guard fail 1st pass / after retry | quality read |
|---|---|---|---|---|---|---|
| **gpt-oss-120b, low** (default) | 313 | 453 ms | 465 ms | 465 ms (577) | 0/22 / 0/22 | Fast and short. Occasional voice slips (now caught by the guard). Once dropped the game-feel menu (Roblox sword). Writes "keep the existing ..." on brand-new pages. |
| gpt-oss-120b, medium | 286 | 602 ms | 631 ms | 631 ms (856) | 0/22 / 0/22 | A little tighter and more faithful than low (kept the sword menu), for about 170 ms more. |
| qwen-3.8-27b | 338 | 1,000 ms | 1,050 ms | 1,151 ms (2,004) | 2/22 / 0/22 | Closest to the founder's reference voice (the sword output is nearly the reference) and best at "propose directions first". Once cut off at 40 chars, and once invented sizes (an engine bug, now fixed). Reasons into a separate field. |
| inkling-2-small | 411 | 889 ms | 933 ms | 1,122 ms (2,019) | 9/22 / 0/22 | Good hedge handling, but wordy and adds scope (the agent case: 561 chars of extra rules). Needs the guard often. |

Recommendation: keep **gpt-oss-120b low** as the default, because the ~1 s promise holds (p90 0.58 s). Offer **qwen-3.8-27b** as a "quality" setting (about 1.1 s median, 2 s p90). Medium isn't worth it as the default.

Variety group (same ask on a fintech dashboard, a game landing page and a portfolio): for every model, no dictionary term appears in all three outputs, and each picked its subject's options (row-to-detail and count-up numbers; key art and scroll-scrubbed scenes; editorial type and thumbnail-to-case-study). "morph" was still written once by gpt-oss low and twice by inkling (quoting the user).

## Open issues
- gpt-oss writes "keep the existing content and subscription form" for a page that doesn't exist yet. A cheap guard rule could flag "existing" or "unchanged" when the build is new.
- The agent case is also the agents pack example, so it partly tests memorization. Add a held-out orchestration case.
- When the guard fires, the retry adds about 350-520 ms. The app should stream into the pill but paste only after `slop_check` passes or the one retry returns.
- The guard misses spelled-out numbers ("thirty-two points") and judges "what stays" scope only by length.
- Hedge detection, subject keywords and kind rules are English only. Spanish and other-language writing triggers are still missing (see `evals/REVIEW.md`).
- The app must send `recent` (last 2-3, same app, under 10 min), call `slop_check` with `context` = selection + window title, and call `slop_score` for the strike-through.
