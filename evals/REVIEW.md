# Pack rewrite: status at stop (2026-12-20)

Stopped by the coordinator before any live eval run. **No pass/fail on real outputs yet: no API calls were made.** Everything below is checked only with `slop --dry-run` (routing and prompt size) and `cargo build/test`.

## What changed
- New domain packs: `roblox.md` (Studio + Luau: client/server split, RemoteEvents, DataStore, TweenService, Humanoid defaults, spatial-query hit detection, MarketplaceService; 37 rows), `native-ui.md` (SwiftUI/AppKit/iOS/Electron/Tauri, HIG terms, "like Wispr Flow / Raycast" traits; 30 rows), `image-gen.md` (42), `video-gen.md` (38, no Sora), `music-gen.md` (40, Suno Style/Lyrics/Exclude), `writing.md` (25).
- Rewritten: `web-design.md` (44 rows), `game-dev.md` (40), `coding.md` (42), `_core.md`, `targets/coding-agent.md`.
- Router and trigger fixes (in the pack frontmatter only, no engine changes):
  - coding: login, form, submit, cookie, redirect, "button doesn't work", "nothing happens", "white screen" and more.
  - Roblox Studio bundle id `com.roblox.robloxstudio` added to the coding-agent target and the roblox domain; Unity, Godot and Unreal editors added to the coding-agent target.
  - Media packs claim their app hosts (Midjourney, Flow, Suno and so on).
  - writing claims Mail, Slack, Messages, Notes, Gmail, Docs.
  - web-design: `ui!` lowered to `ui` and `minimal` removed, so native app requests stop routing to web.
- Founder failure (native app UI treated as a website):
  - Added the case to `cases.jsonl` (#16). With stack `swift, rust` it now routes to `native-ui` only (score 18.0 vs web-design 1.0, dry-run).
  - Core rule 5 now bans invented sizes, accent colors and breakpoints for "minimal" or "clean".
  - Core rule 2 keeps "like <product>" by name and spells out that product's traits.
  - web-design rows no longer inject an accent color or px values for premium, clean, minimal or dark mode, and no longer force mobile-width checks.
- Pack examples changed so they don't copy the eval cases (the old login, N+1, floaty and weak-hit examples were the eval cases themselves).

## Dry-run routing (16 cases)
All 16 route as intended except **#14 (Spanish email)**, which goes to `general`. writing scores only 1.0 because the triggers are English; it needs Spanish and other-language triggers (email, correo, mensaje) or a non-English rule.
#3 (pricing page broken on phone) pulls in both web-design and coding, about 5k tokens of system prompt. That's acceptable, but it's the heaviest case.

## Size (system contribution per domain, chars/4)
web-design ~1,760 tok, game-dev ~1,660, coding ~1,660: over the ~1,500 target. image-gen ~1,450, native-ui ~1,350, video and music ~1,250, writing ~960.

## Engine tests: 4 failing, all from old assertions in `slopcore/src/tests.rs`, not engine bugs
1. `embedded_packs_parse` looks for a game-dev row with the vague phrase "feels floaty" whose first term is "coyote time". The new floaty row leads with fall gravity, which is the correct fix for floaty; coyote time is about forgiveness.
2. `terms_added_picks_new_specific_terms` expects coyote time first. Same cause.
3. `routes_domains` expects "drone shot over tokyo..." to route to `general`. It now routes to `video-gen`, which is the intended new behavior since that pack didn't exist before.
4. `fast_enough_under_5ms`: cold build took 5.6 ms (limit 5 ms), with 8 domain packs loading during a parallel test run.

Either update these assertions or adjust the packs. I didn't touch the tests (out of scope).

## Keep vs rewrite (given the founder's style verdict)
**Style-neutral, worth keeping**
- All `triggers` and `apps` frontmatter, including the routing fixes and the native-ui and roblox routing.
- All vibe dictionary rows: vague phrase -> precise terms. Before reuse, cut the numbers in rows where they act as defaults rather than sharpening what the user said.
- The Roblox and native-UI domain knowledge.
- The eval cases, plus the plan for ~14 more (below).
- Core rules about facts, references, no invented numbers, speech cleanup, stream chatter ("chat", "yo"), language, passing messages through, and no persona or shouting.

**Needs rewriting in the new style**
- `targets/coding-agent.md` skeleton: still a numbered recipe (goal / evidence / approach / scope fence / done-check).
- Every domain `Prompt skeleton` section ("A strong prompt here covers..." bullets).
- Every `Examples` section: they still model "Done when..." endings and a lot of detail.
- `_core.md` rules 6-7 and the Modes block (assumption line, expand-mode acceptance criteria), plus rule 3's "pick one to three terms" guidance if the new style wants even lighter terms.
- Not yet refreshed: the `chat`, `image`, `video`, `music` targets. They're still the old versions, and `video` still lists Sora hosts.

## Not done
- The case list was not extended to ~30. Planned additions: Roblox streamer-style (sword feel, lag, obby kill brick, GUI shop button, sprint), vague web cases, game-feel cases, non-English cases, and short ones ("fix it", "make it pop", "add dark mode").
- No live `slop eval` run, no per-case output judgment, no timings.
