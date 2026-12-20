# Ink redesign: report

The build is at `app/build-ink/slopTranslate.app`. It uses the same bundle id (`dev.sloptranslate.app`) and the same "slopTranslate Local" identity as before. `codesign -dr -` shows the same leaf hash `0f8cab74…`, so the Microphone and Accessibility grants carry over when you swap builds. Nothing in `app/build/` was touched, and the running app was left alone.

Build: `~/.claude/scripts/heavy-lock.sh make BUILD=build-ink`
Previews: `make BUILD=build-ink preview` (or run the binary with `--design-preview <dir>`)

## What changed (UI and presentation only)

| File | Change |
|---|---|
| `UI/Ink.swift` (new) | Design tokens: #0A0A0A / #FAFAFA surfaces that follow the system appearance, ink grays set by opacity only (64 / 40 / 12 %), and the type scale (SF Pro Display headings with tight tracking, SF Pro Text, SF Mono). Shared pieces: Keycap, TermChip, MonoTag, SettleWave (the brand stroke), DrawnCheck, InkButtonStyle, InkField, InkSwitch. WordLayout places each word using the same NSFont metrics SwiftUI uses. MenuBarGlyph is a custom template image. |
| `UI/PillModel.swift` | Smoothed level history (fast attack 0.55, slow release 0.14). Transcript words and prompt words each carry their own timing. Prompt words type in 14 ms apart. If typing falls more than 0.45 s behind the model, the gap drops to 4 ms. After the paste, whatever is still queued lands within 0.7 s. Transcript word *j* dissolves at the moment prompt word *j* appears, so it reads as a word-for-word handover. The done capsule waits for the morph to finish plus 0.35 s, stays 1.6 s, then fades. Message kinds: cancelled, nothing heard, warning, info. `stage()` builds frozen states for previews. |
| `UI/PillView.swift` | Rewritten. Recording is a 220×38 capsule: pulsing white dot plus 28 bars of 1.5 pt, mirrored from the center. Live words grow it into a card up to 560 wide, showing at most 2 lines; older lines scroll up and fade out on the left. On release the waveform flattens into a dotted line with a light sweep while it waits, and a mode tag appears. During the morph, transcript words dissolve (opacity, blur 0→6, drift up) as SF Mono prompt words type in (blur 6→0, drift down). The text area shows up to 4 lines, scrolls automatically and fades at the top. Done is a capsule with up to 4 "+ term" chips (as many as fit). Raw, fallback, cancelled (esc keycap), nothing heard (flat line) and copied-only are each one-line states in the same capsule. Reduce Motion turns all of this into plain crossfades. |
| `UI/PillPanel.swift` | Panel is 640×240. The card sits 28 pt above the Dock area. `dismiss()` waits until the fade-out has played before ordering the panel out. |
| `UI/OnboardingView.swift` | Fixed 560×680 window. Three-line heading in Display 32. Numbered rows 01 and 02 whose ticks draw themselves in, then 03 Try it with an `fn` keycap. Trust is polled every 0.5 s. |
| `Hotkey/Permissions.swift` | Accessibility no longer calls `AXIsProcessTrustedWithOptions(prompt: true)`, which left a stuck system alert. It opens the Accessibility pane instead. Onboarding then shows "Turn on slopTranslate in the list. Not listed? Drag this tile in." next to a draggable app tile (`onDrag` passes the bundle URL). |
| `UI/SettingsView.swift` | Grouped sections separated by hairlines. The hotkey is chosen from keycap tiles. The Literal / Sharpen / Expand control is custom, with an ink plate that slides between options and a one-line explanation for each. Technical values (api key, base url, model, test result) use SF Mono labels and fields. Launch at login uses a custom switch. |
| `UI/HistoryView.swift` | `HistoryList` takes plain data (so it can be previewed). Each row shows what you said (40 %) above the prompt (SF Mono), the chips, then app · time · domain · ms. A "Copy prompt" button appears on hover. Double-click a row to expand it. The empty state teaches: "Hold [fn] and say something sloppy." |
| `UI/WindowManager.swift` | Ink window chrome: transparent title bar, no title text, full-size content, the surface color as background, and draggable by the background. Only History can be resized. |
| `UI/StatusBarController.swift` | Custom glyph: a wave that settles into a line, with a dot at the end while recording. The stats line is in SF Mono. |
| `App/DictationController.swift`, `App/AppDelegate.swift` | Only the pill copy and message kinds changed, plus `panel.dismiss()`. Pipeline behavior is unchanged. |
| `Test/DesignPreview.swift`, `App/main.swift` | Hidden `--design-preview <dir>` flag. It renders the pill through ImageRenderer and the windows through NSHostingView in a borderless offscreen window (never ordered front) captured with `cacheDisplay` at 2×. No permissions are asked and nothing is written outside `<dir>`. |
| `Makefile` | Adds `BUILD ?= build` (so `BUILD=build-ink` builds elsewhere) and a `preview` target. |

engine/, packs/ and evals/ were not touched.

## Preview PNGs (all 2×)
`/Users/ansorjonjuraev/slopTranslate/app/build-ink/design-preview/`
- `pill-01…14`: recording, recording with words, overflow with left fade, released and holding, mid-morph, late morph, scrolled stream, pasted with chips, pasted plain, fallback, raw, cancelled, nothing heard, copied-only.
- `morph-frame-0…7`: the morph driven by the **real** path (`startProcessing`, then `appendPreview` in token-sized chunks, then `showDone`), at 0 / 60 / 120 / 200 / 300 / 450 / 600 / 900 ms.
- `onboarding-1-fresh`, `-2-accessibility` (the inline help with the drag tile), `-3-ready`: each in dark and light.
- `settings-dark/light`, `history-empty-dark/light`, `history-filled-dark/light` (3 entries, first row hovered).
- `menubar-glyph`: idle and recording, on a light and a dark bar, at 4×.
- `zz-chips-*`: the same chips through both render paths (see below).

## Verified
- The build passes and is signed with the stable identity, with the same designated requirement as `build/`.
- `--design-preview` exits 0 and writes 37 PNGs. I looked at each one: pill states at full size, windows at full size, and the morph as a filmstrip. I fixed what looked wrong over two rounds:
  - the recording capsule stretched to the full panel width
  - new lines were clipped during the morph
  - the chip row left trailing space
  - onboarding text was truncated and a row was offset
  - the try box was too narrow
  - the settings placeholder rendered at full ink, and the settings window overflowed
  - the copy button in History overlapped the text
- `make BUILD=build-ink test` (`--pipeline-test`) passes: SpeechAnalyzer, 33 partial results, game-dev, terms "fall gravity multiplier, variable jump height, jump buffering, coyote time", first token 432 ms, release to text 849 ms. This used one Cerebras call with your key.
- No process left running.

## Not verified (needs the live app)
- Real motion at 60 fps on screen. The frames are correct, but frame rate, spring feel and blur cost with about 100 words were not measured. The morph renders only the words in the visible lines.
- Whether the Accessibility pane lists the app without the prompt call. If it doesn't, the drag tile is the fallback. Dragging an app into that list is standard, but I haven't tested it here.
- Hover, the slide animations, the live tick flip, and Reduce Motion, all live.
- The thin vertical notches beside chip outlines in the window PNGs come from `cacheDisplay`, not the UI. The same chips rendered through ImageRenderer (`zz-chips-imagerenderer-path.png`) are clean.
- Light-mode window chrome: the traffic lights are not in the PNGs because only the content view is captured.

## Open items / taste calls for the founder
- **Morph pacing:** after the paste, the rest of the prompt lands within 0.7 s, so long prompts blur past for a moment (`morph-frame-6`). The alternative is a strict 14 ms per word: slower and more readable, and the pill would stay about 1.5 s longer. This is easy to A/B (`compressPending` room, `PillModel.stagger`).
- The menu bar icon stays in its recording state until the pill hides. This was already the case before; `AppDelegate` only updates it when visibility changes.
- Fallback copy still comes from the pipeline ("AI unavailable, pasted your words"). I left it alone to keep pipeline code untouched.
- `PillDemo` (`--pill-demo`) still compiles against the new model, but it opens a window on screen, so I didn't run it.

---

## Review fixes (round 2) and founder decisions

Build: `~/.claude/scripts/heavy-lock.sh make BUILD=build-ink`. Previews: `build-ink/slopTranslate.app/Contents/MacOS/slopTranslate --design-preview build-ink/design-preview` (52 PNGs, exit 0). The preview list above is out of date: the names below replace it. Preview runs set `PillModel.previewMode`, so they never read or write the real one-time flags.

| # | Fix | Where | Preview |
|---|---|---|---|
| 1 | **The morph, rebuilt for legibility.** The prompt types in at the top, line by line, and pushes your words down and out. The two texts never share a line, so mono and proportional are never mixed on one line, and there is always legible text on screen. Your words recede from 64 % to 40 % when the first line opens. Blur is capped at 3 pt. Typing runs at a strict 28 ms per word, with a 0.12 s beat before each new line and a 0.14 s lead-in before the first word. Each word takes 84 ms, so at most 3 words are in transition at once. The card takes its final 4-line height at release. Only the words that fit the 4-line window are animated (`PillModel.windowed`). If the prompt is longer, the last line freezes under a bottom fade and the done capsule follows after 0.6 s. Nothing is raced or compressed anymore (`compressPending` is gone). On the real streaming path, 44 words fill the window and the morph ends 1.99 s after release. | `PillModel.swift`, `PillView.swift` | `pill-04-released-holding`, `pill-05…08-morph-{early,mid,late,frozen}-{text,mono}`, `morph-frame-0…7` (real path) |
| 2 | The card locks at 560 pt with a 56 pt text inset (448 pt column) from the first live word through the morph. Nothing moves at release. | `PillView` | `pill-02`, `pill-04`, `pill-05` |
| 3 | SF Mono is used only for literal values: base URL, model id, the key path, and the optional prompt variant. Everything else is SF Pro Text 13: labels, stats, meta, chips, keycaps, the menu stats line and the onboarding numbers (now gone). The prompt in the pill defaults to **SF Pro Text Medium 13**. `PillModel.promptMono = true` switches it to SF Mono 12. | `Ink.swift`, all views | `pill-05…08-*-text` vs `-mono`, `settings-*`, `history-*` |
| 4 | Replaced by founder decision B (new onboarding, below). | | |
| 5 | Fallback shows an em-dash and "Pasted your words. Rewrite unavailable." (or "You're offline."), with no check. Raw and fallback no longer carry duplicate tags. Copied-only reads "Copied. Press ⌘ V" with keycaps (new message kind `.copied`; the copy is set in `DictationController`). | `PillView`, `DictationController` | `pill-11-fallback`, `pill-12-raw`, `pill-15-copied-only` |
| 6 | Done is one line, the calmer of the two: "✓ Pasted · coyote time, jump buffering +2". It names at most 2 terms. The alternative is chips with no outline on a 10 % fill (`PillView.doneChips = true`). | `PillView` | `pill-09-done-line` (default), `pill-09b-done-chips-alt` |
| 7 | Overflow while recording: older lines scroll up under a 10 pt top-edge fade that keeps only a faint hint. Words are never clipped at the left edge. | `PillView.liveWords` | `pill-03-recording-overflow` |
| 8 | Waiting state: no dot and no boxed tag. The waveform becomes one hairline with a light sweep that runs until the first prompt word. The mode shows only when it isn't Cracked, as plain 11 pt text at 40 %. | `PillView.header`, `Waveform` | `pill-04-released-holding`, `pill-04b-released-tryhard` |
| 9 | Settings: the model section is one row, "Cerebras · gpt-oss-120b · Key saved / Connected", with an Edit button. "Connected" appears once a test or the onboarding key check has passed for this exact URL and model (`ui.verifiedModel`). Fields are 28 pt with a hairline border. Placeholders always use SF Pro Text. The button now says "Turn off Globe shortcut". In light mode the switch's off state is a white knob with a shadow. The window is 640 pt tall (was 760). | `SettingsView`, `Ink.InkField/InkSwitch` | `settings-dark`, `settings-light`, `settings-model-edit-light` |
| 10 | History: the hover plate and the dividers share a 20 pt inset. "Copy" is plain text. "Clear" is a quiet text button that asks "Clear all N prompts?" inline before clearing. Prompts are limited to 3 lines, and own word-boundary truncation fixes "logic.…" by dropping trailing punctuation and adding a single "…". Double-click a row to expand it. The meta line shows the mode only when it isn't Cracked. | `HistoryView` | `history-filled-dark/light`, `history-clear-confirm-dark` |
| 11 | Recording is a 180×36 capsule with the waveform centered and no dot (the calmer option). | `PillView` | `pill-01-recording` |
| 12 | The menu bar glyph fills a 16×11 pt box with a 1.75 pt stroke. The wave is scaled so its tallest peak touches the box. | `Ink.MenuBarGlyph` | `menubar-glyph` (4×) |

### Founder decision A: mode names
Literal → **Unslop**, Sharpen → **Cracked** (the default), Expand → **Tryhard**. The one-liners are "Cleans up your words. Nothing added." / "Says it like an expert. The default." / "The full detailed version." These are display names only (`Mode.displayName` and `Mode.blurb` in `Ink.swift`). The engine still uses literal/sharpen/expand. The new names are used in the Settings mode control, the menu bar menu, the pill mode label, history meta and the onboarding loop.

### Founder decision B: new onboarding (`OnboardingView.swift`, 640×600, always black)
- The opening line is "Speak slop. Paste cracked prompts." Under it, the real `PillView` plays the morph on a loop (`MorphLoop`, with a "Cracked" label). It holds your words, types the prompt, pauses 1.5 s on the result, then fades. One loop takes 5.8 s. Previews: `onboarding-0-loop-{a-holding,b-typing,c-result,d-fading}`.
- Steps appear one at a time. Finished steps collapse into a checked line ("It can hear you").
  - "Let it hear you": `onboarding-1-hear`.
  - "Let it type for you": opens the pane, then shows the inline guide with the draggable app tile. Trust is polled every 0.5 s and the step moves on by itself. Previews: `onboarding-2-type`, `onboarding-2b-type-guide`.
  - "Give it a brain": only shown if there was no key. It has one paste field and a "Get a free key ↗" link to cloud.cerebras.ai. The key is checked with one GET `/models` (no tokens), then saved and the step moves on. It also offers "Skip for now". Previews: `onboarding-3-brain`, `onboarding-3b-brain-bad-key`.
- Handoff: "You're set. Try it in any app." (`onboarding-4-handoff`). After 1.6 s, `WindowManager.shrinkAway` animates the window into the menu bar icon (`StatusBarController.iconFrame`) and closes it. The pill then shows the **hint** state "Hold [fn] in any app and say what you want" (`pill-16-hint`). The hint stays until the first real dictation and comes back after a relaunch until then (`ui.hintPending`). The first successful rewrite shows "✓ First unslop · 3 new terms" once (`pill-17-first-unslop`, `ui.firstUnslopShown`). If Setup is opened when everything is already done, it shows the set line with a Close button and no animation.
- It has no numbered labels, no mono (keycaps use SF Pro Text) and no boxed cards.

### Verified
- The build passes and is signed "slopTranslate Local". `--design-preview` exits 0 with 52 PNGs. I checked each changed preview at 1 pt per pixel or at 2×, in two rounds. Round 1 found these problems, all now fixed:
  - the done line listed all 4 terms (now at most 2, then +N)
  - the overflow peek was too strong
  - onboarding had a dead gap (now 600 pt tall)
  - the settings placeholder rendered in mono
  - the loop was 5.0 s (now 5.8 s)
- `make BUILD=build-ink test` (`--pipeline-test`) passes: release to text 634 ms, first token 296 ms, game-dev, 4 terms. That was one Cerebras call.

### Not verified (needs the live app on screen)
- The handoff shrink-to-menu-bar animation and the hint pill appearing after it. Nothing was launched on screen.
- The key check against the real Cerebras `/models` endpoint. Only its error state was rendered.
- Whether the Accessibility auto-advance works live.
- Motion feel at 60 fps: the line-open beat, and whether the push-down reads as calm in motion. All frames come from the real timing code, but only as stills.
- Taste calls still open: SF Pro Text Medium vs SF Mono for the prompt (`pill-05…08` ×2), and the done line vs chips (`pill-09` vs `09b`).

## Personality (2026-12-20, branch `worktree-agent-a3e411dd3ec89a200`)

The rule: calm Ink everywhere, and personality only in a few exact moments. All new code lives in `Sources/Personality/`: `Slop.swift`, `Drip.swift`, `Eggs.swift`, `SlopStats.swift`, `SlopReport.swift` and `StreamerOverlay.swift`. UI changes are in `PillModel`, `PillView`, `HistoryView`, `OnboardingView`, `StatusBarController`, `WindowManager` and `Ink`. **No hooks in files I don't own.** Nothing under `App/`, `LLM/`, `Engine/`, `Store/`, `Speech/`, `Hotkey/`, `SettingsView` or the `Makefile` was touched. Slop is scored in `Slop.swift`, which calls `slop_score` directly. It uses the transcript `PillModel` already holds, and falls back to a small Swift word list in a build without the engine.

Build: `~/.claude/scripts/heavy-lock.sh make BUILD=build-pers` (the file-access check passes). Previews: `build-pers/slopTranslate.app/Contents/MacOS/slopTranslate --design-preview build-pers/design-preview` writes 78 PNGs and exits 0. `make BUILD=build-pers test` passes: release to text 420 ms, first token 238 ms, one Cerebras call.

| # | What | Evidence (in `build-pers/design-preview/`) |
|---|---|---|
| 1 | **Slop drip.** On release, each slop word is struck through left to right (70 ms). Then it drips: a 160 ms fall that stretches it downward and fades it, staggered across at most 100 ms. Then the remaining words slide left to close the gaps, only within their own line, so no word ever crosses another. A line left empty collapses. The drip lasts 0.29 s for one word and 0.39 s at most. It starts 60 ms after release, while the model is still thinking. "−N slop" ticks in the card header as each word falls, at 72 % opacity, then settles to 40 %. Kinds that drip: filler, restart, repeat, audience, swear, hype. Vague words stay. **Latency:** the paste never waits on any animation. If the whole prompt arrives instantly, its first word waits for the gaps to close, which is 0.12 s later than a real model's first token would land anyway. With no slop there is no wait. **Reduce Motion:** slop fades, and the rest crossfades into place. | `pill-18-drip-0-strike`, `-1-falling`, `-2-closing`, `-3-closed`, `-4-then-typing`, `-5-reduce-motion-mid`. Real path: `morph-frame-1…5`. Console: `drip real path (sloppy): 6 slop words, drip ends 0.450 s, first prompt word 0.570 s`; `(clean): 0 slop words … first prompt word 0.140 s`. The run fails if the drip and the prompt overlap. |
| 2 | **Slop score.** The done line ends in a quiet "30% slop" at 40 %. It is hidden for clean speech and for Raw. The one-line done state is still the default and the chips version is still the alternate. History gets a week strip ("This week 22 prompts 20% slop removed top filler "like" ×14") with a "Slop Report" button. The said line in each entry has its slop struck through, and the meta line shows "15% slop". Stats are computed from History's `said` field, so there's nothing new to store. | `pill-19-done-slop`, `pill-19b-done-slop-plain`, `pill-19c-done-slop-chips-alt`, `history-stats-dark/light` |
| 3 | **Slop Report.** A 1080 × 1350 black-and-white card: a huge "20%" for slop removed, prompts / slop words cut / expert terms added, the top 5 fillers with bars and counts, the "most cracked prompt" (your words with the slop struck, then the terms it gained), and the tagline with sloptranslate.com. Empty week: zeros and "Hold fn and say something sloppy." Opened from History and from the menu bar ("Slop Report…"). The window has Save… (save panel), Copy (image to the clipboard) and Share (`NSSharingServicePicker`). Share writes the PNG to `~/Library/Application Support/slopTranslate/Slop Report.png`. | `slop-report-card`, `slop-report-card-empty`, `slop-report-window-dark/light` |
| 4 | **Easter eggs** replace "Pasted" on the done line. "Cracked prompter · 100 prompts unslopped" shows once. "Streamer mode unlocked · it's in the menu" shows once, when you say "chat, watch this". Then come "certified slop. unslopped anyway." (score ≥ 95, 6 h cooldown), "noted. translated politely." (swearing, 24 h) and "chat can't hear you. I can." (talking to chat, 24 h). The repeatable ones also stay quiet for an hour after any egg. The first-ever unslop keeps its own line. State lives in UserDefaults under `pers.*`: the prompt count (seeded once from History), egg clocks, streamer unlock and streamer on. Preview runs never read or write it. | `pill-20-egg-{cracked100,streamerUnlocked,certified,swear,chat}`. Console: 10 egg rule checks (`egg chat: chat ok` …), and the run fails on any mismatch. |
| 5 | **Streamer mode.** A 640 × 360 always-on-top borderless panel titled "slopTranslate Streamer" (that title is what OBS lists). It shows "said" (slop struck through, with "−6 slop · 30%" on the right) above "what the AI got" (21 pt medium). Live words show while you talk. You can drag it from anywhere. It remembers its position (`setFrameAutosaveName`) and comes back after a relaunch if it was on. "Streamer Mode" appears in the menu, with a checkmark, only after the unlock. | `streamer-overlay`, `streamer-overlay-listening` |
| 6 | **Tagline.** The opener now reads "You write the slop. We do the rest." The alternate is rendered for the pick. No streamer names or likeness appear anywhere. The onboarding loop now drips "uh" and "bro," before the prompt types in. | `onboarding-0-tagline-a-default`, `onboarding-0-tagline-b-alt`, `onboarding-0-loop-drip` |
| 7 | **Polish.** *Word spacing:* the per-word layout rounded every word width up (`ceil`), which added about 1 pt per gap everywhere: the onboarding demo, the morph and the live words. Widths are fractional now. A preview check compares the per-word layout with the whole line (drift 0.00 pt) and fails the run above 1.5 pt. *Empty bottom:* the onboarding window is 560 pt (was 600). The steps still ahead are listed as quiet open dots, hidden while the Accessibility guide is open. *Sample History* is rewritten in the v2 voice: plain English, what not how, vocabulary as options, no px, ms or CSS. | `zz-word-spacing-check`, `onboarding-0-tagline-a-default`, `onboarding-2b-type-guide`, `onboarding-3b-brain-bad-key`, `history-filled-*` |

### Verified
- The build passes, the preview run exits 0 with 78 PNGs, and `make test` passes.
- I looked at every new or changed PNG myself at full size or 2× (contact sheets while iterating), in two rounds. Round 1 found two problems:
  - Gap-closing words slid diagonally across lines and collided. Gaps now close within each line only.
  - The onboarding heading shrank when the guide state ran out of height. The ahead list is now hidden in that state and the heading's height is fixed.
- I also fixed sample-data term mismatches on the card.
- `slop_score` comes through the C ABI: "yo chat, uh so the jump … bro, like …" scores 30 % slop, 6 dripping words.

### Not verified (needs the live app; nothing was launched on screen)
- The drip's feel at 60 fps. Every frame comes from the real timing code, but I only saw stills.
- The streamer overlay live: OBS listing it, dragging the non-activating panel, the saved position, staying above full-screen apps.
- Save, Copy and Share live: the save panel, the share picker anchoring, the image on the clipboard.
- The egg cooldowns over real days, and the 100th-prompt count for an existing user (it is seeded from History's count, so anyone already past 100 sees "Cracked prompter" once on their next rewrite).
- No fresh reviewer has looked at this yet. This was a builder sub-agent with no reviewer to hand off to, so the parent should run one taste review.

### Open items / picks for the founder
- Tagline: A, "You write the slop. We do the rest." (default), or B, "Your job: slop prompts. Our job: the rest." Recommend A: shorter, and it fits the 30 pt heading at full size.
- The Settings toggle for Streamer mode is not added, because `SettingsView.swift` belongs to the other builder. One line there would do: `if Personality.streamerUnlocked { Toggle("Streamer mode", isOn: …StreamerOverlay.shared.show/hide) }`.
- The engine counts "kinda" as a filler, so it drips. Report "vague" covers "sort of"-type phrases. If "kinda" should stay, that's an engine change.
