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
