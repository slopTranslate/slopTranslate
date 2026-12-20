# Frontier judgement: clean-slate engine (new) vs round-2 engine (old)

Judge: **gemini-4-neon-high** via the Antigravity CLI (`agy`), blind (A/B randomized per pair, key kept outside the judge's folder), batches of 19, rubric `evals/frontier-rubric.md`. Rows in `frontier-judgement.jsonl`: `round` r1 = all 93 before the fixes, r2 = the 61 cases re-run live after the fixes and re-judged with a fresh randomization.

## Totals

| | pairs | new wins | old wins | tie | both bad |
|---|---|---|---|---|---|
| **Before fixes, all** | 93 | 58 | 20 | 13 | 2 |
| before, real presses | 37 | 30 | 2 | 5 | 0 |
| before, requests | 56 | 28 | 18 | 8 | 2 |
| **After fixes, all** | 93 | 60 | 17 | 11 | 5 |
| after, real presses | 37 | 30 | 1 | 5 | 1 |
| after, requests | 56 | 30 | 16 | 6 | 4 |
| re-judged 61 only, before | 61 | 34 | 20 | 6 | 1 |
| re-judged 61 only, after | 61 | 36 | 17 | 4 | 4 |

After = the r2 verdict for the 61 re-run cases, the r1 verdict for the 32 unchanged ones.

## Top failure patterns
**New engine (clean slate)**
1. Cleaning polish on requests, the main source of its remaining losses: lowercase starts (up04, up12, up14, ho03), leftover "kinda" / "or something" (up12, ho03, ho04), self-corrections left unsettled ("and not blurry", up07), comma splices.
2. The expert line comes out as a verbless fragment tacked on after the words ("Restraint with generous whitespace...", up08, up11, up32), not as one sentence that reads as options.
3. Feel asks given only the cleaned words, with no levers or done-state, lose to a fuller brief (up05, up06, ho02).
4. Fixed by this review: root cause no longer asked for on bugs (ho11, ho12, ho18 were losses in r1), wrong-domain rows (ho10 depth for a click, ho12 jump for knockback), the person swap (up20), "like the dictation" dropped (rp34), named looks and numbers dropped in video (up18, ho22).

**Old engine (round 2)**
1. Turns talk into orders or specs: questions become audits or explanations (rp12, rp30, rp35, rp36, rp37), statements become tasks (rp17, rp21).
2. Invents facts and deliverables: a window name, 8px grids and 16-18px type, a dictation pill, page sections, call-to-action asks (rp01, rp07, up22, up26, ho07, ho09).
3. Adds keep-unchanged rules that contradict the ask ("keep the layout unchanged" on a redesign, up32, up33) and rewrites other-language writing asks into English prompts (ho07, ho08, ho09).
4. Its wins come from polish: clean, capitalized single-paragraph briefs with a stated done-state.

Cross-check: my own blind pass (Claude Opus 5.5, round 1 only, `frontier-judgement-opus-selfcheck.jsonl`) agreed with Neon on 70 of 93 pairs; on the totals it found new 45, old 15, tie 30, both bad 3.


## Per case (after)

| id | before | after | reason (after) |
|---|---|---|---|
| rp01 | new | new | B fails the meaning gate by inventing a UI spec and deliverables for a macOS permission dialog, whereas A cleans the speech while keeping the speaker's intent and voice. |
| rp02 | new | new (unchanged) | Both pass the meaning gate, but B leaves the raw speech completely uncleaned ("I mean", "So, yeah"), whereas A removes "I mean" and "So" even though it leaves a trailing "Yeah." |
| rp03 | new | new | On a talk/testing utterance where cleaning is the job, B strips the trailing filler "So yeah." while A leaves it untouched. |
| rp04 | new | new (unchanged) | A cleanly removes the leading filler "Okay," while B leaves the raw speech uncleaned. |
| rp05 | new | new (unchanged) | B fails the meaning gate by rewriting "do we only improve and add stuff" (how the prompt engine works now) into "Should we only add new features," whereas A keeps every question and the speaker's voice intact while cleaning fillers. |
| rp06 | tie | tie (unchanged) | Both outputs are identical and appropriately preserve the already-clean remark unchanged. |
| rp07 | new | new | B fails the meaning gate by dropping the user-context topic and closing question while inventing a full spec (file path, pixel sizes, constraints, and mobile widths); A preserves all points, keeps the question, and offers UI vocabulary only as options. |
| rp08 | tie | tie (unchanged) | Both cleanly remove the false starts and fix "in result" to "as a result," differing only by the trivial word "Just" before "FYI." |
| rp09 | tie | tie (unchanged) | Both cleanly preserve the test phrase verbatim, differing only in a trailing period. |
| rp10 | new | new (unchanged) | B cleanly strips the full spoken lead-in "Okay, and", whereas A leaves a stray leading "And" on a standalone question. |
| rp11 | new | new | Both keep the question and facts, but B cleanly removes all filler ("And", "Yeah", "what", "right?") and fixes grammar/capitalization while A leaves multiple tics and a capitalization error. |
| rp12 | new | new | B fails the meaning gate by flipping a direct question into an imperative spec with invented deliverables and an evidence check bolted onto a question, whereas A preserves the user's question and voice. |
| rp13 | new | new | On a conversational question, A removes the opening filler "Oh, so," and fixes capitalization and verb agreement, whereas B leaves the filler and grammar errors intact. |
| rp14 | tie | tie (unchanged) | Both outputs are identical and preserve the already-clean question verbatim. |
| rp15 | new | new | A drops the key symptom ("when I'm speaking, the box is getting too big") and taste word ("minimal") while reframing it as a static "speech input box"; B preserves the real symptom and voice despite leaving rough phrasing. |
| rp16 | new | new (unchanged) | B fails the meaning gate by inventing "ready for release" and erasing the speaker's voice, while A removes the fillers and keeps the speaker's exact question and framing. |
| rp17 | new | new (unchanged) | B fails the meaning gate by shifting "Don't make it public yet" into keeping the report information private and dropping "yet," while A strips "Yeah, so..." and preserves the exact constraint and question. |
| rp18 | new | new (unchanged) | B cleanly removes the full spoken lead-in "Okay, so", whereas A leaves a stray leading "So". |
| rp19 | new | new (unchanged) | Both miss the obvious ASR typo "Made" (should be "Make") and omit a visual check, but B adds concise design craft vocabulary ("restraint with generous whitespace and a signature motion transition") that helps a frontier model avoid generic styling, whereas A is an untouched raw transcript. |
| rp20 | new | new (unchanged) | B fails the meaning gate by dropping the user's core concern about people not wanting the app to ask for file access, whereas A keeps the full question and motivation cleanly. |
| rp21 | new | new (unchanged) | B fails the meaning gate by flipping a conversational remark into a fabricated copywriting spec with invented constraints, while A preserves the user's statement. |
| rp22 | new | new (unchanged) | A invents constraints ("keep existing layout unchanged", unrelated card/eyebrow bans) and contradicts its own fade-and-rise suggestion, while B stays brief, preserves intent, offers motion vocabulary lightly, and adds a browser check. |
| rp23 | old | old | For a pure mic-test utterance, A strips the filler "Okay, so" while B leaves the raw speech completely uncleaned. |
| rp24 | new | new (unchanged) | A keeps the speaker's already-clean polite question intact, while B unnecessarily flips its form and register into a curt command. |
| rp25 | new | new | A fails the meaning gate by inventing style adjectives, deliverables ("two or three distinct visual directions"), and unmentioned branding constraints, whereas B cleanly preserves the user's request. |
| rp26 | new | new | B fails the meaning gate by inventing custom illustrations, multiple design-direction deliverables, and branding constraints while replacing "AI slop" with unrelated clichés; A preserves intent, names specific AI-slop defaults to avoid, and adds a right-sized browser check. |
| rp27 | new | new | A fails the meaning gate by misreading "like the prompt machine" as a simile ("similar to a prompt machine") and dropping "I'm using it right now"; B keeps the real meaning and collaborative voice despite leftover filler. |
| rp28 | new | new (unchanged) | B fails the meaning gate by dropping the "when I say swarm" trigger to issue an immediate order and inventing subagent status updates, while A preserves the conditional, voice, and parallel-agent intent. |
| rp29 | new | new | B fails the gate by inventing a layout/content freeze constraint and turning the build ask into "offer a few fitting options" (contradicting its own browser check); A preserves the "maximum wow factor" goal and voice even though its motion vocabulary isn't framed as options and lacks a check. |
| rp30 | new | new | B fails the meaning gate by conflating the false start ("animation") with prompt conversion and flipping an action request ("find and make it better") into an explanation-only question; A preserves the speaker's actual words without distorting them. |
| rp31 | new | new (unchanged) | B fails the meaning gate by flipping a direct instruction into an unrelated question, while A strips the filler and keeps the speaker's instruction intact. |
| rp32 | new | new (unchanged) | A fails the meaning gate by hallucinating a question about "locking a decision" from a simple mic test, while B outputs the clean "1, 2, 3". |
| rp33 | tie | tie (unchanged) | Both keep the question clean and faithful; B preserves the playful "Yo, chat" voice while A trims the casual address, leaving them within 5 points. |
| rp34 | old | new | Both keep the user's voice and diagnostic question, but A removes the filler ("Like", "I don't know") and tightens punctuation while B outputs the raw speech untouched. |
| rp35 | new | both_bad | Both fail the meaning gate: A drops the user's observation (no processing happened, straight-up dictation) for a generic question, while B drops the comma before "right?"—flipping "didn't happen at all, right?" into "wasn't at all right?"—and leaves the ending garbled. |
| rp36 | new | new | B fails the meaning gate by flipping "being edited" to "appear editable" and keeping the "taxes" mishearing, whereas A catches "texts" and preserves the user's question and voice despite leftover rough phrasing. |
| rp37 | new | new | B fails the meaning gate by flipping a question about system behavior into an imperative command to rewrite spoken input; A keeps the question and core points while removing opening filler. |
| up01 | new | new | A stays a brief in the speaker's voice and keeps their evidence ("looks cheap", "buttons are all over the place"), whereas B over-specifies the button implementation and invents a content/functionality freeze constraint. |
| up02 | new | new | B preserves the user's exact voice and names specific AI-slop patterns to avoid with a responsive check, whereas A invents a constraint keeping the existing layout and content unchanged and softens the brief into generic design copy. |
| up03 | new | new | B fails the meaning gate by inventing unrequested sections ("real reviews", pause/skip/cancel FAQ, box contents) and flipping person ("let you pick"), whereas A stays faithful and concise with a browser check. |
| up04 | new | old | B writes a clean, coherent prompt grounded in the active PricingCard.tsx context, whereas A pastes raw uncapitalized speech with trailing whitespace followed by a disconnected fragment. |
| up05 | old | old | B cleans up the spoken disfluencies and offers relevant scroll-reveal options as a menu, whereas A leaves broken speech syntax ("The cards when you scroll they jump in weird") and glues on an awkward generic fragment ("answers an action"). |
| up06 | old | old | B delivers a clean, tight single-paragraph prompt with the symptom, done-state, desktop scope constraint, and check, whereas A is padded and repetitive ("Fix that" then "Find the root cause and fix it") with awkward phrasing ("Options: ensure no overflow sideways"). |
| up07 | tie | old | A cleanly settles the spoken self-correction ("blurry, actually no not blurry") and guards scope, whereas B carries over the unsettled self-correction ("and not blurry, just"). |
| up08 | new | old | B clearly states the shared-element transition and includes a browser check, whereas A leaves spoken filler ("or something"), writes a garbled fragment ("Morph into a project thumbnail"), and omits any verification check. |
| up09 | old | new | A keeps the speaker's voice and offers Linear-inspired visual directions as a menu of options, whereas B turns styling vocabulary into mandatory instructions and invents constraints like making buttons "share the same size." |
| up10 | tie | new | A keeps the speaker's feel evidence and offers platformer jump/landing techniques as a menu of options, whereas B mandates unrequested deliverables like a dust puff and landing sound. |
| up11 | new | old | A cleanly separates the two issues without guessing the hitbox cause, whereas B pastes a verbless fragment (including a guessed hitbox fix) and leaves the hit-feel goal without a clear action. |
| up12 | tie | old | B cleans the speech into a clear, actionable prompt with scoped constraints, whereas A pastes raw uncapitalized speech with leftover filler ("kinda") and an unintroduced bullet list. |
| up13 | new | new | B fails the meaning gate by dropping key user evidence ("broken again" and the hedged cookie lead), while A preserves every clue in the speaker's voice and asks for a root-cause fix and test output. |
| up14 | old | old | B turns the ask into a clean optimization brief with functional equivalence and a before/after timing check, whereas A pastes uncapitalized raw speech with a comma splice and only a generic "failing case" check. |
| up15 | new | new | B fails the meaning gate by dropping the crucial qualifier "only" ("only on CI"), whereas A preserves the exact clue even though it leaves the spoken self-correction ("No, wait") unsettled. |
| up16 | new | new (unchanged) | A uses valid Midjourney syntax (--ar 16:9) and stays concise and faithful to the user's imagery, whereas B breaks the aspect-ratio flag with a Unicode en-dash (–ar 16:9) and invents unrequested composition details ("composition centered"). |
| up17 | new | new (unchanged) | A keeps the direct ChatGPT request ("Make a picture") and the crucial possessive ("my matcha can"), whereas B drops the request verb (reading like a Midjourney caption) and changes "my matcha can" into a generic "A matcha can." |
| up18 | old | tie | Both produce vivid, faithful Google Flow prompts with matching camera movement, atmosphere, and pacing, differing only in minor phrasing. |
| up19 | old | old | A fails the meaning gate by dropping the "kinda sad" mood, whereas B captures every requested vibe ("melancholic", "warm keys", "laid-back", "rain ambience", "instrumental") in clean Suno tag format. |
| up20 | both_bad | new | A fails the meaning gate by switching language to English, flipping person ("you met" instead of "I met"), and inventing a short call/CTA, whereas B keeps the user's Spanish, first-person voice, and exact intent cleanly. |
| up21 | tie | tie (unchanged) | Both produce the same clean, polite Slack message to Sam with all details intact, differing only in "is moved" vs "has been moved". |
| up22 | new | new | B fails the meaning gate by inventing a mandatory dictation-only floating pill feature and assuming macOS, whereas A keeps the user's reference and frames minimal Swift UI choices as options with a light/dark mode check. |
| up23 | old | old | A cleans out the stream filler into a coherent brief offering game-feel tools "that fit" and guards scope, whereas B keeps vague venting ("so bad", "actually good") and drops an unframed sentence fragment before boilerplate. |
| up24 | new | new | With no window or selection context, B fails the meaning gate by inventing "the primary call-to-action" as the target and locking all other styling, whereas A keeps "make it pop" intact with useful visual direction and a browser check. |
| up25 | old | both_bad | A leaves the raw dictation completely uncleaned (lowercase start, comma splices, no punctuation) with a tacked-on options line, while B invents process constraints (one owner per area, end-to-end list, one-line start/finish updates) and garbles 'execute the code' into 'execute calls yourself'. |
| up26 | new | new | B fails the meaning gate by inventing specific page sections to freeze and an unrequested deliverable ('Offer two or three visual directions'), whereas A stays faithful and names concrete AI-slop defaults to avoid. |
| up27 | old | new | Both pass the gate, but B keeps the speaker's crisp voice and offers sharper game-feel options without A's wordy paraphrasing ('flat and unsatisfying', 'rewarding') or unrequested scope boilerplate. |
| up28 | new | new | A preserves the natural follow-up voice and offers a concise menu of bounce options, whereas B shifts to stiffer wording, prescribes animating on collection, and adds unnecessary scope boilerplate. |
| up29 | new | new (unchanged) | A fails the gate by flipping a question into an imperative order and narrates selected code the agent already sees, while B keeps the exact cleaned question. |
| up30 | new | new | A invents a self-defeating constraint ('Keep the existing motion setup and layout unchanged') and prescribes 'softened timing', whereas B stays faithful, concise, and frames the shared-element suggestion as an option. |
| up31 | old | new | A preserves the 'like morph' reference and offers fintech polish ideas as options, whereas B drops 'like morph', mandates a specific palette ('single trust color'), and invents a layout freeze. |
| up32 | new | both_bad | B fails the meaning gate with a self-contradictory constraint ('Keep the existing content, layout, and Tailwind styling unchanged'), while A appends unframed deliverables ('Cinematic key art, scroll-scrubbed scenes with parallax depth, and a transforming emblem reveal') as requirements rather than options. |
| up33 | new | both_bad | A fails the meaning gate by mandating visual changes alongside a contradictory constraint ('Keep the existing layout, content, and Tailwind styling unchanged'), and B dumps eight unframed features in a raw semicolon list instead of offering options. |
| ho01 | new | new | B fails the meaning gate by inventing deliverables ('highlight a recommended plan', 'distinct accent color') and a self-contradictory constraint ('Keep all existing content, layout, and Tailwind classes unchanged'), while A keeps the speaker's question, evidence, and voice and frames suggestions as options. |
| ho02 | tie | old | Although B drops the word 'cluttered' and makes the Apple HIG items directive, it is clean, well-scoped, and includes a fitting light/dark mode check, whereas A leaves raw unedited speech ('the ... like native ... idk') and has no check. |
| ho03 | old | old | B removes filler cleanly and uses web-appropriate check phrasing ('Run the site'), whereas A leaves 'kind of', redundantly repeats sidebar and search as 'Minimal UI options', and says 'Run the app and look at the screen' for a Next.js site. |
| ho04 | tie | old | Both share the flaw of prescribing acceleration, easing, and anticipation rather than offering options, but B cleans out leftover filler ('kinda'), tightens the dash constraint cleanly, and keeps a consistent voice. |
| ho05 | tie | tie (unchanged) | Both drop "little", add --ar 2:3 and light Wes Anderson atmosphere, and produce nearly identical Midjourney prompts with only minor phrasing differences. |
| ho06 | both_bad | both_bad (unchanged) | Both fail the meaning gate by dropping the song's topic and mood ("about driving at night") and collapsing "driving" into a musical rhythm tag ("driving tempo" / "driving groove"). |
| ho07 | new | new (unchanged) | B keeps the speaker's German and exact meaning, whereas A translates the prompt into English and invents an unrequested call-to-action ("ask for a brief call or a demo viewing"). |
| ho08 | new | new (unchanged) | B stays in the speaker's Russian and preserves the idiomatic "без пафоса", whereas A violates the same-language rule by translating the prompt into English—even though B missed capitalization and ending punctuation. |
| ho09 | new | new (unchanged) | A stays in French and preserves the speaker's exact request, while B translates the prompt into English and invents unrequested requirements ("brief", "own the responsibility", "explain the next steps"). |
| ho10 | old | new | A preserves the speaker's taste words ('flat', 'no oomph') and offers fitting press-response options, whereas B drops them for awkward wording ('give a stronger hit') and invents a contradictory constraint ('Keep the button's ... existing styling unchanged'). |
| ho11 | old | tie | Both are tight, faithful bug prompts with strong verification checks; A names the regression and done-state explicitly while B preserves 'it used to work' verbatim in the speaker's voice. |
| ho12 | old | tie | Both preserve both issues with offsetting trade-offs: A offers better knockback physics options (including gravity) but has a comma splice and an ambiguous 'fix it', while B separates the two bugs cleanly but suggests camera shake for floating enemies and adds minor scope boilerplate. |
| ho13 | new | new | A fails the meaning gate with a bloated spec that invents constraints, assumes optional fields, asks for 2–3 proposals, and freezes copy; B passes the gate faithfully despite being minimal and lacking a check. |
| ho14 | new | new | A fails the meaning gate by dropping the current-state evidence ('just a photo and a price') and mandating invented features (variant selection, reviews/guarantees, no stock images), while B cleanly keeps the speaker's exact intent and evidence. |
| ho15 | new | new | B fails the meaning gate by dropping the speaker's evidence ('twenty charts'), inventing layout prescriptions and loading/empty states, and contradicting itself ('Keep the existing ... layout structure'), while A keeps the evidence intact and offers minimal-UI levers. |
| ho16 | old | old | A fails the meaning gate by writing 'but we haven't heard back from you yet,' directly violating 'not needy' (and adds a Subject line), whereas B stays brief, non-needy, and includes the ten paying users. |
| ho17 | new | new (unchanged) | B stays brief and true to the speaker's voice while unpacking "not cringe" crisply, whereas A bloats into a repetitive spec (saying "avoid buzzwords" twice) and invents a generic LinkedIn hook/role/CTA outline. |
| ho18 | old | old | B defines the done-state and keeps scope tight without A's clunky duplicate 'Fix it. Find the root cause and fix it' splice, despite B dropping 'all'. |
| ho19 | tie | tie | Both keep meaning, stay brief, avoid guessing implementation, and add the same browser check; A's slightly clearer persistence and layout guardrail offsets B's closer match to the speaker's natural voice. |
| ho20 | old | old | A keeps clear that the headphone lifts up and uses natural phrasing ('resting'), whereas B's 'gentle upward lift' before 'crane orbit' blurs subject motion with camera motion and uses awkward 'perched'/'the device'. |
| ho21 | new | new (unchanged) | B stays clean, brief, and faithful to the speaker's voice, whereas A fails the gate by inventing an unrequested deliverable ("two or three concept variations") and adds a stiff, bloated negative list that works poorly for image generation. |
| ho22 | old | new | A fails the meaning gate by inventing a mug, steam, dolly-in, static frame, specific lighting, and a 4s/4s split while misusing 'jump-cut', whereas B stays concise and faithful to what was said. |
| ho23 | new | new (unchanged) | A gives Suno a focused, faithful tag line, whereas B overloads the style box with invented instrumentation ("orchestral swells", "choir pads") that clashes with pixel-game chiptune and risks choir vocals despite "no lyrics". |


## Polish pass (2026-12-20)
Six fixes from Neon's ideal rewrites, then the 83 cases whose system prompt changed (every model call except image, video and message targets) re-run live (`clean-slate-runs/polish-rerun.jsonl`), and 17 of them re-run again after three follow-up tweaks (`polish-rerun2.jsonl`). Judge: gemini-4-neon-high, blind, A/B randomized, opaque pair ids, key outside the judge's folder, run with `--dangerously-skip-permissions` from a scratch folder holding only the brief, rubric and batches. Each changed case judged twice: final vs the old engine, final vs the previous new output. 16 outputs came back byte-identical to the previous new output; they keep their earlier verdict and count as ties against it. Rows: `round` = polish, `cmp` = vs_old | vs_prev.

| | final wins | other wins | tie | both bad |
|---|---|---|---|---|
| **final vs previous new, 83 changed** | 24 | 15 | 41 | 3 |
| final vs old, 83 changed | 64 | 9 | 8 | 2 |
| previous new vs old, same 83 | 57 | 14 | 7 | 5 |
| **final vs old, all 93** | 67 | 12 | 12 | 2 |
| real presses (37) | 30 | 1 | 5 | 1 |
| requests (56) | 37 | 11 | 7 | 1 |

Before the polish pass, all 93: new 60, old 17, tie 11, both bad 5. No regression against the previous new outputs (24 to 15).

**Deterministic counts on the 83** (previous -> final): lowercase first letter 8 -> 0, doubled or trailing spaces 2 -> 0, leftover "kinda" / "or something" 4 -> 2, "Fix it. Find the root cause and fix it" echo 7 -> 0. Guard retries 4 -> 5. First-token median 382 -> 366 ms, p90 1383 -> 901 ms.

**Follow-up after the first re-judge.** Of the 19 previous-new wins, three patterns came from the fixes themselves: "Find the root cause first, then run the tests" never asked for the fix when they hadn't said "fix" (ho11, up13); "Options that fit: avoid ..." on anti-slop lists (rp26, up26); and kept "right?" tics (rp07, rp11, rp16). Tweaks: the "first" wording only when they said fix, otherwise "Find the root cause and fix it, then ..."; the options sentence starts with what the options are for, and avoid lists start with "Avoid"; a "right?" after a suggestion is a tic. On those 17 cases, previous-new wins went from 10 to 6.

**Still losing to the previous output:** "right?" tics kept on talk (rp11, rp16), the "X options that fit:" label reading as a template on chat and image targets (ho17, up17), a few cleaning misses (rp27 "Like", ho14 run-on), and up23 row choice. up19 lost the "cozy" mood.
