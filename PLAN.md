# slopTranslate: plan

Hold a key, say a sloppy request, let go: an expert prompt lands in whatever app you're in, in about a second.
Mac first. **Now: the open-source version only** (bring your own key). A paid version (no key, hosted model) comes later, if needed.

## What makes it win
1. **Instant.** Words appear live while you talk; the expert prompt is pasted in under ~1 s after release.
   Measured: Cerebras `gpt-oss-120b` (reasoning low) gives first text in 0.39 s and a full 1,200-char prompt in 0.60 s.
2. **Expert, not generic.** Domain packs turn vibe words into the terms experts use
   ("jump feels floaty" -> coyote time, jump buffering, variable jump height, faster fall gravity).
3. **Precise.** Sharpen what you said, never add scope. Assumptions become one line the agent can push back on.
4. **Contextual.** Knows the app (Cursor vs Midjourney vs Suno), the project (stack from package.json etc.), your selection.
5. **Addictive.** A small "+ coyote time, + jump buffer" flash after each paste teaches you the vocabulary;
   history shows before/after; stats count prompts upgraded and terms learned.

Competitors (Wispr Flow "prompt upgrade", BridgeVoice, Cadence, Vibe Dictate) do one generic rewrite. The packs are the moat.

## Architecture
```
slopTranslate/
  engine/      Rust workspace: slopcore (lib, C ABI) + slop (CLI: translate, eval)
  packs/       markdown knowledge packs (domain + target), embedded in the engine at build time
  app/         Swift menu bar app (SwiftUI + AppKit), built with Makefile into slopTranslate.app
  research/    prompt-craft study notes with sources (input to packs)
  evals/       slop cases + side-by-side results (feed the website benchmarks)
  site/        sloptranslate.com (static)
```

### Rust engine (`slopcore`): the brain, pure and synchronous, no network
- `slop_build_request(input_json) -> json`: router + pack assembly -> `{system, user, domains, target, model_hint}`.
- `slop_terms_added(input_json) -> json`: pack terms present in the output but not in what the user said (for the flash).
- `slop_free(ptr)`.
- Router is rule based (no extra AI call): pack `triggers` keywords scored against transcript + context,
  target from app bundle id / URL host. Top 1-2 domains above threshold, else `general`.
- Modes: `literal` (clean grammar only), `sharpen` (default), `expand`.
- User packs in `~/.config/sloptranslate/packs/` override built-ins.
- The `slop` CLI shares the engine, does the HTTP (OpenAI-compatible streaming), and runs evals.
  It is also a free tool for terminal users: `echo "make the jump less floaty" | slop`.

### Swift app: everything that touches macOS
- Hotkey: hold Fn (CGEventTap); fallback Right Option; Esc cancels; hold Fn+Ctrl = raw dictation (no rewrite).
- Audio: AVAudioEngine, starts instantly, no clipped first word.
- Speech: Apple SpeechAnalyzer on-device (live partial words, free, no key, private).
- Context: frontmost app + bundle id, window title, browser URL, selected text (with the Electron/Chromium
  accessibility opt-in so Cursor/VS Code/Slack/Chrome expose text), project root detection for IDEs/terminals
  -> stack hints from package.json / Cargo.toml / pyproject / CLAUDE.md, cached per project.
- AI call: OpenAI-compatible streaming client (default Cerebras `gpt-oss-120b`, reasoning low). Key in Keychain.
- Insert: pasteboard + Cmd+V, verify, restore previous clipboard, mark ours transient/concealed so clipboard managers skip it.
  Secure (password) fields: never paste.
- Failure: AI error/timeout (3 s) -> paste the cleaned raw transcript and say so in the pill.
- UI: black and white, Wispr-style. Floating pill at bottom center (waveform while talking, live words,
  streaming prompt, then "+terms" flash). Menu bar icon. Settings (key, hotkey, mode, provider). History (before/after).
  Onboarding: mic + accessibility permissions, key, one practice run.

### Packs
Markdown with frontmatter (`id`, `kind: domain|target`, `name`, `triggers`, `apps`), sections:
`Vibe dictionary` (vague -> precise), `Prompt skeleton`, `Anti-slop`, `Examples` (before/after).
v1 domains: web-design (UI, motion, premium look), game-dev, coding (bugs, features, refactors, backend), image-gen,
video-gen, music, writing. Targets: coding-agent (Claude Code/Cursor/Codex), chat (ChatGPT/Claude), image, video, music.

## Locked pipeline (2026-12-20)
Prompt rule: **a brief, not a spec. Name the what, never the how** (we don't see the code: only words, app, window, file name, selection; the agent sees the code and owns the how). Bugs = symptom, never a guessed cause. Vague asks = expert vocabulary as a menu of options the agent picks from; very vague = agent proposes 2-3 directions first.
 Intent in one clear line + the 1-3 exact expert words that change the outcome + the reference's real traits + what not to touch. Plain readable English. Fixes precise, creative asks a short brief, structure only in Expand.
1. Hear: speech engine gets vocabulary hints (project identifiers + pack terms).
2. Understand: request kind (fix / create / question / message / agent) + domain + target.
3. Remember: last topic + 2-3 prompts per app for ~10 min (follow-ups stay on topic).
4. Look: app, project stack, selection; later the visible chat history.
5. Translate: packs inject terms without numbers unless precision was asked; anti-slop tiered (asked -> 2-4 named patterns; open new build -> one line, A/B tested; fixes -> none).
6. Check before paste (Rust, <1 ms): facts kept, nothing invented, no labels, length cap; one retry.
7. Deliver: morph animation, "+ term" chips (tap = one-line explainer), Fn+Z = back to raw words.
8. Learn: terms learned, history, per-project memory.
Growth: slop score card, streamer mode (OBS overlay: what they said vs what the AI got), slop-test benchmarks on sloptranslate.com.
Quality loop: every pack change runs the slop test; founder's eye has the final say.

## Personality (2026-12-20, approved)
Calm Ink everywhere; personality in a few precise places:
1. The morph shows the slop: filler words ("uh", "like", "bro", "chat") struck through and dripping away, the rest straightens, the prompt types in, "-7 slop" ticks.
2. Slop score: "62% slop" in the pill; History stats (fillers this week); a shareable black-and-white Slop Report card.
3. Easter eggs (rare): talking to "chat" -> "chat can't hear you. I can."; 95%+ slop -> "certified slop. unslopped anyway."; swearing -> "noted. translated politely."; 100th prompt -> "Cracked prompter"; "chat, watch this" -> unlocks Streamer mode (OBS overlay: said vs what the AI got).
4. Tagline: "You write the slop. We do the rest." (alt, nod to the viral streamer line: "Your job: slop prompts. Our job: the rest."). No streamer names or faces in the product.
Modes: Unslop / Cracked (default) / Tryhard.

## Latency budget (after key release)
speech finalize ~100-200 ms (already streaming) | engine <5 ms | AI first text ~0.4 s, full ~0.6 s | paste ~50 ms -> **~1 s**.
Routing and context capture happen while the user is still talking.

## Work order
- [ ] P0 (parallel, now): prompt-craft research x3 | Rust engine + CLI | Swift app shell end to end
- [ ] P1: write the core translator prompt + packs from research (Opus)
- [ ] P2: link engine into app, live test in Cursor, Claude Code (terminal), Chrome, Notes; edge-case checklist below
- [ ] P3: evals: ~30 slop cases, raw vs translated, side by side; fix packs that don't clearly win
- [ ] P4: launch: make the GitHub repo public (MIT), README + demo GIF, DMG, sloptranslate.com with how-it-works + benchmarks

## Edge-case checklist (must pass before launch)
Fn key captured without triggering emoji picker | first word never clipped | Cursor/VS Code selected text readable |
clipboard restored | password fields skipped | focus changed during dictation | empty/silent recording -> nothing pasted |
network down -> raw transcript fallback | permissions lost after update -> clear re-grant prompt | AirPods (later).

## Website: sloptranslate.com (owned)
Open source only, nothing for sale. One page, black and white like the app:
1. **Hero:** one line + a looping demo (someone mumbles a request, the expert prompt lands in Cursor). Download (DMG) + GitHub buttons.
2. **How it works:** hold Fn, talk, release; live words -> pack router -> expert prompt -> pasted. Show a real before/after.
3. **Benchmarks:** per domain (web design, game dev, coding, image, video, music), the same sloppy sentence sent raw vs translated:
   - side-by-side results (screenshots of the site/game/image each prompt produced),
   - a score from a blind judge (which result is better, how often translated wins),
   - speed: time from releasing the key to the pasted prompt (p50/p95).
   Built from `evals/`, so every number on the page can be re-run from the repo.
4. **The packs:** browse what it knows (vibe dictionary examples per domain); how to write and contribute a pack.
5. **Privacy + setup:** on-device speech, your own key, nothing stored on our side; 3-step install incl. the Open Anyway step until signed.
Hosting: static site in `site/` (Vercel or GitHub Pages), domain pointed at it.

## Distribution
- Unsigned build works today (users: System Settings > Privacy & Security > Open Anyway).
- Apple Developer Program ($99/yr, individual) -> Developer ID + notarization removes the malware warning. Enrollment ~48 h+.
- Not the Mac App Store (sandbox blocks pasting into other apps).

## Decisions
- 2026-12-20: own code, written from scratch. FreeFlow (MIT) read only as a list of problems, no code copied.
- 2026-12-20: Rust = engine + CLI, Swift = all macOS + UI. Apple on-device speech. Cerebras gpt-oss-120b default.
- 2026-12-20: UI black and white Wispr-style for now; real design pass later.

- 2026-12-20: open-source version first; subscription only later, if needed.
- 2026-12-20: repo github.com/slopTranslate/slopTranslate, private until launch. Website sloptranslate.com = how it works + benchmarks, nothing for sale.

## Open
- Later, if needed: paid version (hosted proxy + license keys, pricing).
- Apple Developer enrollment (user).


## Handoff (2026-12-20, end of day 1)
**State:** app works end to end and the founder dictates with it daily. Running copy: `app/build-ink2` (Ink design, compact 440 pt pill, engine v2 packs, no file access by default). `app/build` is the old copy.
**Done today:** research x3; Rust engine + packs (brief voice, what-not-how, vocab as menu); engine v2 (request kinds, guard `slop_check`, `slop_score`, memory field, 18 tests); model bake-off (keep gpt-oss-120b low, ~465 ms; qwen-3.8-27b = optional quality mode ~1.1 s); Ink design + review fixes; Unslop/Cracked/Tryhard; new onboarding; compact pill; file reading opt-in + build check. Evidence: `engine/REPORT.md`, `evals/ab-v2.html`, `app/DESIGN-REPORT.md`.
**Next, in order:**
1. App wiring for v2: call `slop_check` before paste (one retry), pass `recent` memory, use `slop_score` spans.
2. Personality: slop drip in the morph, "-N slop" + slop score in pill, History stats, Slop Report card, easter eggs, Streamer mode; tagline "You write the slop. We do the rest." on the onboarding opener.
3. Providers: Settings menu (Cerebras default, Groq, OpenRouter, OpenAI, Ollama/LM Studio) + automatic failover on rate limit; "Quality" mode on qwen-3.8-27b.
4. Speech vocab hints, Fn+Z undo to raw words, tap-a-chip explainer.
5. Fix onboarding demo word spacing; verify shrink-to-menu-bar animation live.
6. Release: slop test on real builds -> benchmarks, README + demo GIF, LICENSE, DMG, sloptranslate.com (`site/`), public repo. Needs founder: Apple Developer enrollment ($99) for notarization.
**Open taste picks for the founder:** prompt font in pill (Text vs Mono, recommend Text); done state (one line vs chips, recommend one line); tagline wording.
**Engine open items:** gpt-oss sometimes says "keep the existing content" on brand-new pages; orchestration eval case overlaps the agents pack example; detection is English-only.
**Flag:** PR #1 from BatuCani (org branch, 19 files) is open and untouched; founder to confirm that account should have access.

### Update (2026-12-20, later)
Built and merged: v2 wiring (pre-paste guard + one retry, never pastes a partial stream, follow-up memory, provider picker Cerebras/Groq/OpenRouter/OpenAI/Ollama/LM Studio/Custom with failover, Speed/Quality, speech vocab hints, Fn+Z undo), personality (slop drip, "-N slop", slop % in done line and History, Slop Report card, easter eggs with cooldowns, Streamer overlay + Settings switch once unlocked, tagline), site/ + README + MIT LICENSE + docs/demo.gif + app/scripts/make-dmg.sh. Running copy: `app/build-v3`. Reports: `app/REPORT-WIRING.md`, `app/DESIGN-REPORT.md` (Personality), `site/REPORT.md`.
Unverified live: Fn+Z in real apps, non-Cerebras providers (no keys), speech-hint effect, drip motion at 60 fps, Streamer overlay in OBS, Slop Report Save/Share, site hero animation in a real browser.
Left before public launch: founder live test; one fresh taste review of the app + site; Apple Developer enrollment -> sign + notarize DMG; GitHub release v0.1.0; host site/ at sloptranslate.com; flip repo public. Optional: slop test on real builds for benchmarks; engine C ABI for pack vocabulary (user packs in speech hints); decide on "kinda" counting as slop; PR #1 (BatuCani) decision.

### Update (2026-12-20, prompt upgrades)
Kept after A/B (engine/REPORT-UPGRADES.md, evals/upgrades-ab.md): only matching vocab rows are sent; the engine picks fix / tweak / redesign / build; a per-domain check line for coding-agent targets; guard blocks file names from the window title (founder: rarely right), meta leaks ("the tool", "ask it to"), root-cause talk outside fixes, and "keep" on new builds. Dropped: "one pro addition" (net worse, behind a switch). Web: median 450 -> 301 ms, first-pass guard rejects 3/8 -> 0/8. A slim rewrite of _core.md was tested and lost: the rewriter model needs concrete vocab. Running app: app/build-v4.
Next round: named references get dropped or blurred (Linear -> "a linear style", Wispr Flow dropped) and a named look still gets "two or three directions"; page-type knowledge (subscription landing: how it works, plans, cadence, FAQ); fixes get two check lines; Spanish email lost "in Spanish" and became a tweak; Tryhard camera prompt grew a checklist; feel tweaks (janky) detected as fix. Then the real test: run prompts through Claude Code on fixture projects and compare results.
