# Option X, "One shot": report

Open `site/lab/x/index.html` straight from disk. Videos: `site/lab/x-desktop.mp4` (1440×900, 31.7 s) and `site/lab/x-phone.mp4` (390×844 @2x, 32.3 s).
`build-x.py` regenerates `index.html` from the live `site/index.html`: same page, with the hero swapped for the story. `x.js` builds the stage.

## The story, beat by beat (timeline seconds at 1x, total 47.3; scroll maps to T)
One black pill is the shared element. It is a single clip-path shape, keyframed through every state: dot, capsule, caption panel, prompt card, the app's input, and back.

1. **Scene (0 to 1.9).** A Mac desktop (grain, menubar) and a "Cursor" window whose preview holds a cheap white landing page: Times, a crooked bevelled button, a tiny offset "Learn more", an X-box screenshot. The camera starts pushed in (scale 1.08, low). The headline drifts up and blurs out as the camera settles.
2. **Fn held (1.0 to 5.8).** The pill grows from a dot into a capsule (back-ease), then into a caption panel. The fn keycap is lit. The live waveform runs on a smoothed voice envelope, with each word kicking it. Case 1's said line appears word by word at 0.14 s/word (blur-to-sharp rise).
3. **Release (5.8 to 8.0).** The strikes draw. Each filler becomes an SVG goo blob (blur plus alpha-threshold matrix, with stdDeviation animated). Three head, neck and tail drip strands per filler fall with gravity (`y ∝ v^2.4`), fuse, then pinch off below the pill. The gaps close with FLIP: the survivors move from the measured "with filler" layout to a hidden "without filler" clone.
4. **Morph (8.0 to 10.8).** The pill expands into a large card. Each survivor that matches a prompt word flies on an arc, with scale, blur and a crossfade at landing, into its place in the real prompt. The rest of the prompt materialises in reading order. "restraint", "generous whitespace", "considered typography" and "single accent color" get a glint sweep and an underline draw. A mono tag counts up to **797 ms** (case 1 `total_ms` 796.9).
5. **Paste (11.2 to 12.8).** The card shrinks into the chat input, the pill dissolves into it, and the message posts. "Thinking" plays with a shimmer, while a light band passes over the preview.
6. **Payoff (about 12.0 to 15.0; scene 1 now ends at 15.84).** The preview starts as the AI-slop TaskFlow page (`SLOP` in x.js, `.slop` in x.css): purple-to-cyan gradient, radial halo, faux code grid, Inter, a tracked-caps eyebrow pill, gradient buzzword headline, glowing misaligned buttons, a pulsing Live stats row and three glass cards with emoji icon tiles and side-tab borders. The morph strips it in order: the chip, stats, extra buttons and emoji tiles pop off (scale, blur, fade); the halo fades; the gradient drains (saturate to 0); a solid ground sweeps in under the slop's own elements; the headline crossfades into solid ink ("Plan the work. Ship it.", Schibsted Grotesk); the buttons snap onto a 12-column grid that flashes on; the three cards collapse into the first three rows of a task list (IDs, statuses, assignees, tabular dates); last, the one signal-orange accent (#ff6b2c) fills the primary button. Exponential ease-out throughout.
   Fixtures: `node site/lab/fixtures/build.mjs` writes `before.html` and `after.html` straight from the marked blocks in x.js and x.css (`fixture:begin/end`, `fixture:before/after/end`). `impeccable detect --no-config` (file scan plus browser scans at 1440x900 and 390x844): before trips 15 rules, after trips 0. `PAGE=<index.html>` makes `tools/shoot.mjs` and `tools/record-x.mjs` work on any copy of the page; videos `site/lab/x2-desktop.mp4` and `x2-phone.mp4`.
7. **Next use cases (15.4 to 43.4), about 3 beats each.** The pill detaches from the input and drops to a capsule. The next app is revealed through an **iris centred on the moving pill**, while the window frame morphs shape, the old pane dims and shrinks, and the title swaps.
   - Roblox Studio (case 23): a floaty swing that does nothing, then the prompt, then wind-up, a strike, a **hit-stop freeze**, a white hit flash, sparks, a ring, knockback and a camera shake.
   - Midjourney (case 16): the codex-generated cafe image resolves out of noise (noise fade, blur and desaturate to sharp).
   - Suno (case 19): 64 music bars rise left to right in warm colour, with style tags from the prompt and a playhead.
   - Slack (case 21): the message posts, then "Sam is typing…".
8. **End (43.4 to 47.3).** The pill travels to centre and becomes the frame of the "slop" logo (cloned from the nav wordmark, clip reveal). Then the headline rises word by word, then the lede, then the CTAs open out of a capsule clip.

Below the story: the full original page. h2s rise word by word with blur, blocks open out of a pill-shaped clip-path, struck words draw their strike (`::after`, WAAPI pseudoElement) and sag, and the table bars grow.

## Techniques
- `render(T)` is a pure function of T: reversible, and the scrubbing is eased (an exponential follow on scroll). Autoplay starts after 2.2 s idle in view by gently scrolling the page, and stops on any wheel, touch, key or pointer input. `?noauto` and `?nosmooth` are for tests.
- The rail (01 to 05) is clickable for chapter jumps. A CSS `view-timeline` hairline progress bar shows where `animation-timeline` is supported. The story itself uses a rAF loop that runs only while it is in view.
- Only transform, opacity, filter and clip-path are animated. Style writes are cached, so unchanged values are never written.
- All content is verbatim from `evals/round2-runs/final-up.jsonl` (cases 1, 23, 16, 19, 21), including `‑`, `–ar 16:9` and `’`. The tokenizer asserts that it re-joins to the exact said line.
- No-JS: the original static hero plus a case-1 said/prompt figure. Reduced motion: the stage snaps to the end states with a fade.
- Font: Inter variable (OFL), vendored at `vendor/InterVariable.woff2` (344 KB, taken from a local copy). There is no CDN and no JS library.
- The cafe image is `assets/cafe.jpg`, from `codex exec` with its built-in image tool (subscription), first try.

## What I checked
- Stills via `tools/shoot.mjs` (seeks T): about 60 frames across both sizes. Contact sheets from 12 stills per final video, plus full-size checks of the payoff, the drips, the card, the iris morph and the end frame.
- Recorder `tools/record-x.mjs` (record.mjs with a speed profile): desktop 53.9 fps average, 7 gaps over 50 ms. Phone 55.1 fps, 6 gaps. Zero JS errors. That fps is the headless screencast rate, not a real-device measurement.
- No-JS (scripts disabled) and reduced motion (emulated): both screenshotted and both render.
- Self-critique, round 1. Weakest: the payoff's lower half (the glow pooled under a hard-edged frame) and the clipped chat bubble. Fixed with a masked product frame and the glow behind it. Also fixed: words lagging the pill, a too-short hit-stop, and slow entrances.
- Self-critique, round 2. Weakest: a blank dark beat in the payoff (the wash arrived before the premium elements). Fixed by syncing them. The faint ghost text behind the end frame was fixed with a deeper dim.

## Not verified / open
- Only headless Chrome has been tested. Safari's SVG goo filter on HTML and real-device 60 fps are unverified.
- Fixed in review: the dark wash now has a feathered edge (its clipped disc sits in a wrapper that blurs while it travels); phone windows are taller (min(H-290, 0.64H)) so the lower half is no longer empty; page entrances trigger just before entering, run shorter, and anything scrolled past without intersecting shows at once; the end-frame dim is oversized so the camera zoom never exposes its edge.
- Still open: no narration line during the story telling a first-time visitor what each beat is (hold fn, slop drops, expert prompt, pasted, result); fast scrolls still catch the privacy cards mid-entrance.
- Promoted to `site/` (index.html, style.css, x.css, x.js, vendor/, assets/). `build-x.py` reads the old live hero and no longer applies now that `site/index.html` is X.
- There's no fresh-eyes reviewer pass yet.
- Next step: have the founder watch both MP4s, then a fresh reviewer compares them against WOW-BRIEF.md.

## x3: native scroll, time-driven hero (2026-12-20)
The founder found the entry flickery and the scroll cheap. Causes confirmed by frame capture: the page painted the "How it works" section first (story had no height until JS), then a pile-up frame of the unlaid stage, then the hero (desktop CLS 1.14); autoplay called `scrollTo` every frame; the timeline lagged the finger; a 4,500 px pinned section.
- The story is now a one-viewport film (`.story` = 100svh, tucked under the nav). T runs on a clock: plays in view, pauses offscreen / tab hidden, holds the end frame 4.5 s, dips back to scene 1. The opening plays at 0.62x so the headline is readable; the first motion starts ~400 ms after first paint.
- Rail 01 to 05 jumps (short opacity dip, never a hard cut), with `aria-current` and the progress hairline; `.xpp` pause/play (bottom right; top right of the rail row on phones). Hover never pauses. Reduced motion: still frames, rail jumps to each scene's end state, play steps through them with fades.
- First frame: `x.js` is `defer blocking="render"` in the head, Inter is preloaded with `font-display: optional` (no swap, ever), stage children stay hidden until laid out, and a calm fade covers browsers that painted first.
- Page below: visible by default; one 420 to 480 ms expo ease-out per block, started 60% of a screen before it arrives, skipped if already on screen, never repeated. No page scroll code except the nav-anchor click handler (smooth unless reduced motion).
- Also fixed: the numbers table escaped its scroller and made phones lay out at 546 px (`.bake { position: relative; contain: layout }`).
- Tool: `tools/x3.mjs` (probe = CLS + 100 ms frames on a throttled cold load; check = behaviour; record = 8 s film then real wheel / touch scroll). Serve the site over http first. `record-x.mjs` is obsolete (it scrubbed via `scrollFor`); `shoot.mjs` now seeks with `__X.seek`.
- Measured (headless Chrome): CLS first 3 s desktop 1.144 -> 0, phone 0 -> 0; first painted frame is the composed hero, identical frames until motion. rAF during scroll: desktop 59.2 fps / 0 long -> 60 / 0; phone 55.7 fps / 3 long (worst 367 ms) -> 59.8 / 0. Videos `site/lab/x3-desktop.mp4`, `x3-phone.mp4`.
- Open: real Safari/iOS (no `blocking="render"` there: the fade path) and real-device fps are unverified; fast flings can still catch a card mid-fade.

## x4: before/after divider in the preview (2026-12-20)
Visitors read the slop preview as our own site. Now the first frame is a comparison: the crafted page sits over the slop one, clipped at a divider (`clip-path` on `.clean`), with "What AI usually makes" / "After slopTranslate" chips (phone: "AI slop" / "After"), a 2 px line and a round chevron handle.
- The film moves it (`divFilm` in x.js): idle sweep 50 → 62 → 40 → 50, a glide to all-slop while the user speaks (labels out), a right-to-left reveal sweep on paste (faint white falloff on the edge, each part of the page settles 8 px as the edge uncovers it, then the accent fills), and a settle back to 50% with the labels in. The old per-element slop morph, wash and grid flash are gone. Scene 1 result beat is 0.6 s longer.
- Interaction: drag anywhere on the preview (mouse, touch, pen), `role="slider"` handle with arrows / Shift / PageUp / PageDown / Home / End and live `aria-valuenow`. The visitor's position holds while dragging, hovering or keyboard-focused, then glides back to the film after 4 s idle. Loop and rail jumps reset to the film. `touch-action: pan-y`, so vertical swipes on the preview still scroll the page. Labels fade rather than sit on either page's nav.
- The crafted page is now centred (headline, sub, buttons on columns 5 to 8, list max 660 px) so its half reads at a 50% split; its nav lost "Product".
- Reduced motion: a static 50% split, still draggable. No JS: unchanged static hero (no slop page shown).
- Checked (headless Chrome, `tools/x4.mjs` = drag/touch/keyboard test + 26 s recording; `tools/x3.mjs probe` for CLS): CLS first 3 s 0 / 0 (desktop / phone); drag follow error 0, `scrollX` 0 for mouse and touch; held at 0.78 for 2 s, then back on the film; keys 50 → 40 → 45 → 100; vertical touch swipe over the preview scrolled 301 px; loop returns to the 50% split; rAF 60 fps, 0 long frames; no JS errors. `impeccable detect` after.html: 0 findings. Videos `site/lab/x4-desktop.mp4`, `x4-phone.mp4`.
- Open: real Safari / iOS touch untested; no fresh-eyes review yet.
