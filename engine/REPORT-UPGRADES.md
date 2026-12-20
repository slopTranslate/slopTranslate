# Prompt engine upgrades: A/B report (2026-12-20)

33 deduplicated cases (`evals/upgrades-cases.jsonl`, from web-cases, cases and ab-cases). Each step is one full eval on Cerebras `gpt-oss-120b` (reasoning low), `--delay 3000`. Each step was built on top of the previous one, with compile-time switches so every step is its own binary. Median values. "Guard 1st" = first-pass guard failures; every case passed after the one retry except one (u5 #9, length). n = 1 run per step, so a single case can swing on sampling noise. I judged quality by reading every case side by side, not by a metric.

| Step | Verdict | System chars | Prompt tokens (cached) | Total ms | Guard 1st | Notes |
|---|---|---|---|---|---|---|
| Baseline | | 11,061 | 2,747 (2,432) | 423 | 6/33 | |
| 1. Matched rows only (u1b) | **Kept** | 9,436 | 2,294 (1,792) | 367 | 7/33 | Rows sent only when their vague words were said; vocabulary and avoid list moved below `# This request` |
| 1-variant: 1 best example (u1) | Dropped | 9,065 | 2,210 (1,664) | 350 | 3/33 | Cheaper, but the model copied the example's content |
| 2. Kinds tweak/redesign/build (u2) | **Kept** | 9,436 | 2,300 (2,048) | 397 | 4/32 | One network error (#17), not the engine |
| 3. One pro addition (u3 → u3b → u5) | **Dropped (switch off)** | +75 | +30 | | | First wording did nothing; the stronger wording was net worse |
| 4. Domain check, coding agent only (u4) | **Kept** | 9,577 | 2,348 (1,920) | 349 | 3/33 | |
| Guard checks + window file hint (u5) | **Kept** | 9,577 | 2,345 (2,048) | 378 | 7/33 | More first-pass fails is the point: the new checks catch things |

## 1. Matched dictionary rows
- **Rule:** a row is sent when one of its vague phrases is in the transcript (word match, or all its content words by a rough stem), or when two different strong words from its phrases appear ("broken" + "phone"). Subject nouns like page or button don't count toward that pair. No match means no vocabulary block (fallback: none). Literal mode gets no vocabulary. Examples: the first two stay in the cached static prefix.
- **Result:** tokens down 16%, latency down 56 ms. The static prefix is byte-identical across requests (tested).
- **Quality:** equal on most cases, better on some. #11 kept the "unfair deaths" hurtbox row and dropped the root-cause talk. #16 picked up the wallpaper composition row. #15 (literal) is clean.
- **u1 variant:** dropped. With one example picked by word overlap, #3 (a new coffee page) copied "dark, dense, precise small type" from the Linear example, and #29 (a question) turned into a fix.

## 2. Kinds
- Detection runs in this order: message, agent, question, then image/video/music targets → build. Next: new-build phrases with no hard bug words → build; redesign words (cheap, generic, ugly, boring, AI slop, redo, revamp...) → redesign; fix words → fix; anything else → tweak. When the engine is unsure, the tweak line is neutral ("if it's new, there is nothing to keep").
- The old value `create` still parses (as tweak), so stored memory keeps working. Swift stores and prints the string only: `make BUILD=build-v4 unit` gave 61 passed, 0 failed.
- **Better:** #3 lost "Keep the product description, pricing cards… as they are". #7 (navbar) has no root-cause line. #28 (follow-up) keeps the earlier sparkle and sound.
- **Neutral:** redesign prompts sometimes repeat the rule back: "keep content and functionality, but change layout, type, color and motion".

## 3. Pro addition: dropped
- The first wording had no visible effect on 33 cases.
- With the stronger wording, 2 picks were what you'd want: #7 "a smooth transition for the background color change" and #8 "preserve the scroll position when you return".
- Against that: #32 "a looping hero video" (a new asset), #33 "a delayed hover lift" (a generic effect, even though the line banned it), #27 a duplicate of the particle burst it had already listed, #4 a gradient "as a professional touch", and in builds (u3b #3) invented page sections.
- The code stays behind `PRO_TOUCH`. The guard now fails the label "pro touch".

## 4. Checks
- Coding agent only: web "phone and desktop width", game "playtest it", roblox "Play mode, two players", coding "run the failing case or the tests", native "run the app, light and dark mode".
- Image, video, music and chat prompts got none (verified: #16-21).
- Domain skeletons lost their generic screenshot lines.
- One fix along the way: the native check said "simulator for iOS" and #22 (a Mac app) got "iOS simulator". It was reworded, but the new wording is not re-run.

## Guard
- New checks: a file name the user didn't say (window-title files no longer count, and the Window line now carries a hint); meta leaks ("the tool", "ask it to", "ask to preview", "the agent should", "pro touch"); "root cause / find why / identify why" on tweak, redesign or build; "keep … unchanged / as is / existing" on build.
- All are tested (21 Rust tests pass).
- In the evals, the meta leaks the old guard missed ("Ask to pick", "Ask to view a screenshot") are now caught.

## Unsure / left undone
- No run with the final shipped combination (pro touch off, the reworded native check, the "write me" build phrases). It is closest to u4 plus the guard. `evals/upgrades-ab.md` shows u5 with pro touch on.
- Fixes that are really feel tweaks (#5 janky, #30 smoother) still say "find the root cause". Soft fix words still map to fix.
- "Linear" as a named reference was dropped in a few samples (u1 #1, u2 #1). No guard check for kept references yet.
- Non-English requests (#20, Spanish) fall back to an unsure tweak.
- One sample per step: the latency differences (±50 ms) are within noise.
