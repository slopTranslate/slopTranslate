# Route gate: as_said / clean / translate

The bug: answering a numbered choice in Claude Code with "1, 2, 3" came out as "What does the sequence 'one, two, three' refer to...". The engine now decides first whether there is anything to translate at all. The decision is local and rule based, a few microseconds (test `gate_under_1ms`; the whole build request stays at a 0.3-0.5 ms median).

## Routes
| route | when | what happens |
|---|---|---|
| `as_said` | a whole reply: choice picks ("1, 2, 3", "two", "option B", "the second one", "A and C", "let's go with option two"), approvals in EN/ES/PT/IT/DE/FR/RU/UK/UZ ("yes", "go ahead", "lock it in", "sounds good, ship it", "sí, dale", "да, давай", "ja, mach weiter", "mayli, rahmat"), mic checks ("test test", "one two three", "can you hear me?"), or a lone name, link, number, version, path or identifier ("Postgres", "version 16", "src/app/page.tsx", "useAuthStore", "React Native") | no model call, even without an API key. The engine returns `as_said`, its local cleanup: leading fillers out, first letter capitalized (not for links or paths), no full stop added on short replies, spoken number lists turned into digits ("One, two, three." becomes "1, 2, 3") |
| `clean` | no ask, but a real sentence: it opens like a statement ("we're", "the", "it was", "because", "I meant") or has a statement verb, and has 3 or more words | mode is forced to `literal` (grammar only), whatever mode the user picked |
| `translate` | everything else | as before |

## Rules (conservative: a missed ask is worse than a missed downgrade)
Checked in this order. The first one that matches decides.
1. **Whole reply.** If every token is a reply phrase, pick phrase, number, number word or choice word (up to 8 tokens), the route is `as_said`. A single extra word ("do it **again**", "option B **but make it darker**") breaks the match.
2. **Explicit ask, so translate** (`asks: true`):
   - any `?`
   - a question start ("why", "how do", "is there", "explain")
   - a wish ("I want", "can you", "let's", "please", "should", "maybe", "instead", "what if")
   - a request verb in verb position (~200 of them; "the new build" and "the deploy" count as nouns after a determiner)
   - any word from the intent lists: fix, broken, feel, look, redesign, anti-slop, precision, agent and build words
   - extra problem words ("pop", "weird", "not", "doesn't", "too", "more", "again", "still", "also", "feels", "looks", "forever", "blank", "behind", "typo", "always", "randomly", "stopped"...), also in inflected forms ("crashed" matches "crash", "flickering" matches "flicker")
   - an "-er" comparative ("bigger", "darker"; nouns like "header" and "user" are excluded)
   - an "-ize" or "-ify" verb
3. **Caution, so translate** (`asks: true`): speech in another language that isn't a known reply (the ask lists are English), more than 30 words, a follow-up opener ("and the footer", "now", "also", "what about").
4. **Lone item, so `as_said`**: up to 3 tokens with none of the above. It must be an identifier, link or number, a single word, or all capitalized words (a name). Two lowercase words ("header sticky") can be a clipped ask, so they don't qualify.
5. **Pack trigger hit in what was said** (top domain score at or above 1.5, scored without the window or app context), so translate.
6. **Statement**, so `clean`. Otherwise translate with `asks: false` ("no statement shape").

## Guard backstop
`slop_check` takes `asks` (default true, so nothing changes for callers that don't pass it). When `asks` is false and the mode is not literal, the output fails with an issue starting `Nothing was asked here` if it adds a `?`, adds an ask form the user didn't say ("can you", "please", "fix", "explain"...), or runs past 2x the said length plus 60 characters. The app and the CLI retry once. If the retry still fails, they fall back to the clean route: one literal call, or the local cleanup if that call fails.

## Wiring
- Engine output JSON: `route`, `route_reason`, `as_said` (only on as_said), `asks`. Input: `gate` (default true; `false` always translates). A forced `kind` also skips the gate. Documented in `engine/include/slopcore.h`.
- CLI: `slop eval cases.jsonl --dry-run` prints each case's route against its `route` field (default translate) and exits 1 on any mismatch. Also `--route <r>` filters cases and `--no-gate` turns the gate off. Live eval and `slop "<text>"` honour the routes: as_said makes no call and skips the delay.
- App: `Pipeline` returns before the API key check on as_said. On clean it sends the literal request, and on a translate answer that still invents a request after the retry it uses `cleanFallback`. `Output.route` and `HistoryEntry.route` are recorded (older history still decodes). The pill shows "Pasted as said" (check plus text, Ink, same layout as Raw; no slop tag, no egg, no first-unslop). An as_said paste disarms Fn+Z, because the paste already is the user's words and any older paste is no longer the last edit. Raw (Ctrl) is unchanged.

## Eval: `evals/passthrough-cases.jsonl` (53 cases: 25 as_said, 10 clean, 18 must-translate)
`slop eval ../evals/passthrough-cases.jsonl --dry-run`: **53/53 as expected**. With `--no-gate`: 18/53, so only the translate cases match and the gate is what moves the rest.

| # | note | app | said | expected | got | reason | kind | pasted as said |
|---|---|---|---|---|---|---|---|---|
| 1 | the bug: numbered choice | claude | One, two, three. | as_said | as_said | reply | tweak | 1, 2, 3 |
| 2 | digits choice | claude | 1, 2, 3 | as_said | as_said | reply | tweak | 1, 2, 3 |
| 3 | one number | claude | two | as_said | as_said | reply | tweak | 2 |
| 4 | option letter | cursor | option B | as_said | as_said | reply | tweak | Option B |
| 5 | ordinal pick | claude | the second one | as_said | as_said | reply | tweak | The second one |
| 6 | two letters | chatgpt | A and C | as_said | as_said | reply | tweak | A and C |
| 7 | pick head | cursor | let's go with option two | as_said | as_said | reply | tweak | Let's go with option two |
| 8 | yes | claude | Yes. | as_said | as_said | reply | tweak | Yes |
| 9 | go ahead | terminal | yeah go ahead | as_said | as_said | reply | tweak | Yeah go ahead |
| 10 | do it | claude | ok do it | as_said | as_said | reply | tweak | Ok do it |
| 11 | continue | claude | continue | as_said | as_said | reply | tweak | Continue |
| 12 | lock in | claude | lock it in | as_said | as_said | reply | tweak | Lock it in |
| 13 | sounds good ship it | slack | sounds good, ship it | as_said | as_said | reply | message | Sounds good, ship it |
| 14 | spanish yes | chatgpt | sí, dale | as_said | as_said | reply | tweak | Sí, dale |
| 15 | russian go | claude | да, давай | as_said | as_said | reply | tweak | Да, давай |
| 16 | german weiter | cursor | ja, mach weiter | as_said | as_said | reply | tweak | Ja, mach weiter |
| 17 | uzbek ok | slack | mayli, rahmat | as_said | as_said | reply | message | Mayli, rahmat |
| 18 | nope | terminal | nope | as_said | as_said | reply | tweak | Nope |
| 19 | test test | claude | test test | as_said | as_said | reply | tweak | Test test |
| 20 | counting | cursor | one two three | as_said | as_said | reply | tweak | 1, 2, 3 |
| 21 | hear me | chatgpt | can you hear me? | as_said | as_said | reply | tweak | Can you hear me? |
| 22 | lone name | claude | Postgres | as_said | as_said | lone item | tweak | Postgres |
| 23 | lone version | terminal | version 16 | as_said | as_said | lone item | tweak | Version 16 |
| 24 | lone link | slack | https://sloptranslate.com/pricing | as_said | as_said | lone item | message | https://sloptranslate.com/pricing |
| 25 | lone file | cursor | src/app/page.tsx | as_said | as_said | lone item | tweak | src/app/page.tsx |
| 26 | lone identifier | cursor | useAuthStore | as_said | as_said | lone item | tweak | useAuthStore |
| 27 | stack fact | claude | we're on Postgres 16 and it's deployed on Fly | clean | clean | statement | tweak |  |
| 28 | state answer | cursor | the user is logged out at that point | clean | clean | statement | tweak |  |
| 29 | meant | claude | I meant the mobile one | clean | clean | statement | tweak |  |
| 30 | answer with yes | claude | yeah, it's the staging database, not prod | clean | clean | statement | tweak |  |
| 31 | because | claude | because the API key lives in the env file | clean | clean | statement | tweak |  |
| 32 | slack fact | slack | uh the deploy went out at three and everyone has the new build | clean | clean | statement | message |  |
| 33 | chatgpt context | chatgpt | I'm a teacher and my students are twelve | clean | clean | statement | tweak |  |
| 34 | terminal answer | terminal | it was the second migration | clean | clean | statement | tweak |  |
| 35 | statement only | cursor | this is the onboarding flow for new users | clean | clean | statement | tweak |  |
| 36 | conservative: pack trigger (webhook) keeps translate | claude | um so the data comes from the Stripe webhook | translate | translate | domain words (2.0) | tweak |  |
| 37 | make it pop | cursor | make it pop | translate | translate | ask: verb "make" | tweak |  |
| 38 | it's broken | claude | it's broken again | translate | translate | ask: "broken" | fix |  |
| 39 | why slow | claude | why is this slow | translate | translate | ask: question | question |  |
| 40 | misaligned | cursor | two buttons are misaligned | translate | translate | ask: "misaligned" | fix |  |
| 41 | choice plus ask | cursor | option B but make it darker | translate | translate | ask: verb "make" | tweak |  |
| 42 | yes plus ask | claude | yes and also fix the header | translate | translate | ask: verb "fix" | fix |  |
| 43 | floaty | cursor | the jump feels floaty | translate | translate | ask: "floaty" | tweak |  |
| 44 | so slow | terminal | this is so slow | translate | translate | ask: "slow" | fix |  |
| 45 | modal | cursor | the modal doesn't close | translate | translate | ask: verb "close" | fix |  |
| 46 | follow-up footer | claude | and the footer | translate | translate | ask: follow-up "and" | tweak |  |
| 47 | bigger | cursor | bigger | translate | translate | ask: comparative "bigger" | tweak |  |
| 48 | dark mode | cursor | dark mode | translate | translate | ask: "dark" | tweak |  |
| 49 | refactor | claude | refactor | translate | translate | ask: verb "refactor" | tweak |  |
| 50 | statement with want | claude | the user wants to export as CSV | translate | translate | ask: wish "wants" | tweak |  |
| 51 | russian ask | claude | сделай кнопку больше | translate | translate | ask: "сделай" | build |  |
| 52 | two then wish | claude | two, and I want the tests to run first | translate | translate | ask: wish "i want" | tweak |  |
| 53 | not working | slack | the login is not working on safari | translate | translate | ask: "not working" | message |  |

Two cases started with the opposite expectation and were settled on purpose. "uh the deploy went out at three and everyone has the new build" was first sent to translate because of the verb "build". The determiner rule fixed that: "the new build" is a noun, so it is now `clean`. "um so the data comes from the Stripe webhook" stays `translate` because the coding pack trigger "webhook" fires, and the brief says pack trigger hits keep translate. The case records that as a conservative expectation.

Adversarial probes I tried and fixed before writing the tests (all translate now, and in `gate_near_misses_translate`): "it crashed", "it froze", "the score is always zero", "there's a typo in the title", "the agent stopped halfway", "the login takes forever", "the page is blank", "the dropdown is behind the modal", "header sticky", "users get logged out randomly".

## Regressions: existing suites in dry-run
Every existing case must stay on translate. Checked by `slop eval <suite> --dry-run` and by the unit test `gate_keeps_existing_suites_on_translate`.

| suite | cases | still translate | changed route |
|---|---|---|---|
| `evals/upgrades-cases.jsonl` | 33 | 33 | 0 |
| `evals/round2-holdout.jsonl` | 23 | 23 | 0 |
| `evals/web-cases.jsonl` | 8 | 8 | 0 |
| `evals/round2-blind.jsonl` | 56 | 56 | 0 |
| `evals/ab-cases.jsonl` | 22 | 22 | 0 |
| `evals/cases.jsonl` | 16 | 16 | 0 |
| **total** | **158** | **158** | **0** |

## Live clean outputs (Cerebras gpt-oss-120b, low; `--route clean --delay 3000`)
One 429 came back on case 7; the CLI honoured Retry-After (53 s), then the call went through. Guard: 0/9 failed on the first pass. Median 41 characters.

| said | pasted (literal) | first token |
|---|---|---|
| we're on Postgres 16 and it's deployed on Fly | We're on Postgres 16 and it's deployed on Fly. | 510 ms |
| the user is logged out at that point | The user is logged out at that point. | 288 ms |
| I meant the mobile one | I meant the mobile one. | 613 ms |
| yeah, it's the staging database, not prod | It's the staging database, not prod. | 326 ms |
| because the API key lives in the env file | Because the API key lives in the .env file. | 285 ms |
| uh the deploy went out at three and everyone has the new build | The deploy went out at three and everyone has the new build. | 343 ms |
| I'm a teacher and my students are twelve | I'm a teacher and my students are twelve. | 264 ms |
| it was the second migration | It was the second migration. | 673 ms |
| this is the onboarding flow for new users | This is the onboarding flow for new users. | 281 ms |

All nine are grammar-only: nothing was added, no request and no question. The only liberty the model took was writing "env file" as ".env file".

## Tests
- `cargo test --release`: 38 passed (7 new: `gate_passthrough_cases`, `gate_keeps_existing_suites_on_translate`, `gate_near_misses_translate`, `gate_as_said_text`, `gate_clean_forces_literal_and_is_reported`, `guard_rejects_invented_requests`, `gate_under_1ms`).
- `make BUILD=build-gate unit`: 91 passed, 0 failed. The new "route gate" section covers: as_said makes no network call and pastes "1, 2, 3"; as_said works with no key; the near miss translates; clean sends the literal prompt; a question invented twice falls back to a literal call; a failed literal call falls back to the local cleanup; raw is unchanged; old history decodes; as_said disarms Fn+Z.
- Design preview: `app/build-gate/design-preview/pill-10b-pasted-as-said.png`, checked at full size.

## Not verified
- I didn't run it in the live app on screen (per the brief). The paste path, the pill timing on an instant as_said and Fn+Z after an as_said are covered only by unit checks and the preview render.
- The live clean run covered 9 calls. There was no live run of the guard's clean fallback against the real model; the stub tests cover it.
- Single lowercase words that are neither verbs nor problem words ("sticky", "tailwind") go as_said. That's right as an answer to a question, but a clipped one-word ask would be pasted as is. Fn+Z can't help there, since nothing was rewritten.
