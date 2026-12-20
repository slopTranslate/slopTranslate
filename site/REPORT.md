# Release kit: report (2026-12-20)

Nothing committed, pushed, deployed or uploaded. App code, `engine/`, `packs/` untouched.

## Files
- `site/index.html`, `style.css`, `demo.js`, `favicon.svg`, `og.png` (112 KB total). Static, no framework, no external fonts/CDNs/trackers (grep-checked). System font stack (SF on Mac).
- `README.md`, `LICENSE` (MIT, "slopTranslate contributors"), `docs/demo.gif` (109 KB, 800x224, loops).
- `app/scripts/make-dmg.sh <app> <out-dir>`: stages a `ditto` copy + `/Applications` symlink, `hdiutil create` UDZO, volume "slopTranslate", `hdiutil verify`. Signing / notarytool / stapler steps commented in place. Test DMG: `app/build-dist/slopTranslate-0.1.0.dmg` (1.4 MB).

## Site sections
Hero (tagline, Download + GitHub, looping morph demo over 5 real eval cases) / how it works + per-app output shapes + "same sentence, three projects" (eval cases 20-22) / modes / 10 areas with one real before/after each / numbers / privacy / open source + pack excerpt / download + Open Anyway note / footer.

## Where every claim comes from
- Prompts: verbatim from `evals/ab-v2.md` (gpt-oss-120b low unless labelled). Roblox uses qwen-3.8-27b (labelled), because the default's output for that case is weak. Writing (Slack note) and Unslop (flaky test) come from the 2026-12-19 run in `evals/results.md` (labelled). Only edit: U+2011 non-breaking hyphens became plain hyphens. The hero's 4th example (cheap-looking hero) uses the gpt-oss-120b medium output, labelled, because the low output has a voice slip ("Ask you to show...").
- Struck filler: real char spans from `engine/target/release/slop score` (local, no API call). "-N slop" = `removed_words`.
- Numbers: 407 to 227 median chars (n=12), guard failures 8/12 to 0/22, invented numbers 6/12 to 0/22, a 2/4 rerun note, 465 / 453 / p90 577 ms (n=22), four-model table, engine 0.37 / 0.085 ms. All from `engine/REPORT.md`. The page says plainly that a blind judge hasn't been measured and that times leave out speech and paste.
- Privacy lines checked against code: secure-field skip + transient/concealed pasteboard (`Insert/Inserter.swift`), key file (`Store/KeyStore.swift`), file reading off by default (Settings).
- No streamer name or likeness anywhere. The eval note "xQc-style" in `engine/REPORT.md` stays out of the site.

## Verified
- Desktop 1440 full page and true 390 mobile (headless Chrome clamps windows to 500 px, so I rendered the page in a 390 px iframe), both read at full size. Two fix rounds: hero padding, the said line now collapses while the prompt streams (tighter pill), solid idle waveform line, contrast raised to AA (`--ink-3` #808080), the overlap where a dripped word sat on its neighbour (it's hidden now before it collapses), unmeasured copy removed ("most people never leave Cracked").
- Morph stages checked with `?demo=N&stage=listen|struck|drip|stream` (freezes one moment) and `?demo=N` (finished state). `prefers-reduced-motion` shows the finished examples without animation.
- DMG mounted privately (`-nobrowse`): volume "slopTranslate", `Applications -> /Applications`, `codesign --verify --strict` passes, `diff -rq` against the source app finds no differences, detached. The script prints usage with no args and an error for a missing app.

## Not verified
- The live animation timing in a real browser. Headless virtual time doesn't advance CSS animations reliably, so I checked every stage frozen and the sequence logic in code, but haven't watched it play. Do one look in Safari.
- The GIF shows the app's current morph, without the filler drip (that's still on the app's to-do list). Regenerate it from new preview frames once the drip ships (the ffmpeg command is in this report's history: concat of `morph-frame-*.png`, crop 1000x280+140+190, scale 800, 64-colour palette).
- Signing / notarization path (needs the Apple Developer account).
- `og.png` and the `og:` URLs assume the site is served at https://sloptranslate.com/.

## Next step
Lead: review copy, then commit `site/ README.md LICENSE docs/ app/scripts/make-dmg.sh`. For a release: `~/.claude/scripts/heavy-lock.sh app/scripts/make-dmg.sh app/build-ink2/slopTranslate.app app/build-dist` and upload the DMG to a GitHub release, so the `/releases/latest` links resolve.
