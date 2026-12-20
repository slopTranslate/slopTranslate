# Round 2 report

Round 2 shipped in fbc0bb1 (blind review: new beat old 28 to 20, 8 ties; held-out set 13 to 8). The runs are in `evals/round2-runs/`.

## Fix pass (2026-12-20)

The blind review found four regressions. Each now has a guard check (or an instruction fix) and a unit test. The test inputs pass the old guard (checked with the old binary) and fail the new one.

1. **Midjourney params after a dash** (up16, `–ar 16:9`). `guard::dashed_params`: on image and video targets, an en or em dash after a space, followed directly by a parameter name (ar, v, style, s, chaos, q, no, stylize, weird, seed, ...), fails with "write `--ar`, not `–ar`". Prose dashes ("cafe—no people", "rain — soft light") pass. The fix doesn't normalize the text: the C ABI and the Swift paste path only carry `ok` and `issues`, so the retry handles it. Test: `image_parameters_need_two_hyphens_not_a_dash`.
2. **"Keep the Tailwind classes/styling unchanged"** (ho1, up32, and also up33). `guard::keeps_impl`: a keep, leave or preserve sentence that names a stack word the user didn't say (tailwind, css, classes, stylesheet, components, markup, props, hooks) fails. "styles" and "styling" count only on a redesign, and not when the sentence says "other", because "keep all other styling as it is" on a small tweak is a scope fence (narrowed once, after the first version flagged 7 of the 64 shipped outputs, and 3 after). Literal mode is skipped. Test: `keep_lines_name_content_and_function_not_the_stack`.
3. **"let you pick"** (up3). The phrase was already in META, but the retry message ("talk to the tool as you") read as approval of "let you pick". The message now says: the user picks, so write "so I can pick". The generic meta message now also says the user is "I"/"me". Added: "you can pick", "you can choose", "for you to choose" and "for you to pick", flagged only when an offer word (options, directions, variants, ...) comes earlier in the same sentence. "Let me pick" and "you can pick the library" pass. Test: `picking_from_options_is_the_users_voice`.
4. **Literal mode dropped "only"** (up15). Cause: the literal instruction said "keep only the final version of self-corrections" but never said to keep it verbatim. Fixed in two places. The instruction (`lib.rs`, Mode::Literal) now asks for the final version word for word. In the guard, `lost_correction` fails in literal mode when only, never, always or not appears after the last "no wait", "actually", "I mean", ... and is missing from the output (a "n't" contraction counts as not). Test: `literal_mode_keeps_the_corrected_part_word_for_word`.

### Verified on real output (Cerebras gpt-oss-120b, `--delay 2500`)

Runs: `evals/round2-runs/fix-up.jsonl` (33) and `fix-ho.jsonl` (23), compared with `final-*.jsonl`.

| case | shipped round 2 | fix pass |
|---|---|---|
| up16 | `–ar 16:9` | `--ar 16:9` |
| up15 | "passes and then fails on CI" | "it passes and then fails. It fails only on CI." (instruction fix, first pass) |
| up32 | keeps "Tailwind styling unchanged" | guard fired, retry keeps "the page copy, navigation links, sign-up"; in 2 re-runs after the message rewording, clean on the first pass |
| ho1 | keeps "Tailwind classes unchanged" | guard fired, retry keeps "pricing information / plan data" (2 of 2 re-runs) |
| up3 | "let you pick the best fit" | no meta leak; offers a menu of styles (still over 600 chars, as before) |

| metric | final-up | fix-up | final-ho | fix-ho |
|---|---|---|---|---|
| first-pass guard fail | 6/33 (18%) | 8/33 (24%) | 5/23 (22%) | 5/23 (22%) |
| still failing after retry | 1 | 1 | 1 | 0 |
| median total ms | 387 | 454 | 379 | 423 |
| median first-pass ms | 359 | 413 | 365 | 381 |

The new checks fired on 2 of the 56 first passes (up32 and ho1), both real targets. The rest of the latency rise is in the first pass, before any guard runs, and this run hit many 429s, so it is provider variance, not the guard (which runs in under 1 ms).

Side by side, no other case got worse because of these checks. The differences are normal sampling variance.

### Open items (not in scope)
- ho19 (fix run): "Use Tailwind dark-mode utilities for the styling" in a tweak. The guard doesn't catch it because "Tailwind" alone isn't an `impl_tokens` hit.
- Both ho1 re-runs added a "monthly/annual toggle" that nobody asked for (scope creep on the retry).
- ho9 (fix run): the French reply prompt was written in French rather than in English asking for French.
- up3 is still over the 600-character cap after its retry, as it was in round 2.
