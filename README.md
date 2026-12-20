# slopTranslate

**You write the slop. We do the rest.**

A Mac menu-bar app. Hold Fn, say what you want however it comes out, let go: an expert prompt is pasted into the app you're in (Claude Code, Cursor, ChatGPT, Midjourney, Suno, anything with a text box). Free, open source, bring your own AI key.

![slopTranslate: a sloppy spoken line turns into an expert prompt](docs/demo.gif)

Site: [sloptranslate.com](https://sloptranslate.com)

## Install

Needs macOS 26 on Apple silicon.

1. Download the DMG from [Releases](https://github.com/slopTranslate/slopTranslate/releases/latest), open it and drag slopTranslate to Applications.
2. Open it. The build isn't notarized by Apple yet, so macOS blocks the first launch. Go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway**. You only do this once.
3. Allow **Microphone** (so it can hear you) and **Accessibility** (so it can paste into other apps). The onboarding walks you through both.
4. Paste an API key. The default is [Cerebras](https://cloud.cerebras.ai) with `gpt-oss-120b`, the fastest setup we measured. Any OpenAI-compatible provider works: in **Settings > Model > Edit**, set the base URL and model for Groq, OpenRouter, OpenAI, Together, Fireworks, or a local server on `localhost`.
5. Hold Fn and talk.

## How it works

1. **Hold Fn and talk.** Apple's on-device speech model writes your words live in a small pill at the bottom of the screen. Hold Right Option instead if Fn is taken.
2. **Let go.** A Rust engine scores your words for filler, works out what you're asking for (a fix, something new, a question, a message, a job for an agent), picks the domain packs that match and the target app, and builds one request. That takes well under a millisecond.
3. **One model call.** Your provider turns that request into a short brief: what you want in one clear line, the expert words that change the result, what to leave alone. A local check runs before the paste and catches invented numbers, made-up code names, headings and padding, with one retry.
4. **Paste.** It pastes into the field you were in and puts your clipboard back. Hold Ctrl as well to paste your plain words with no rewrite. Esc cancels.

It reads which app you're in. Cursor or Claude Code gets a brief for a coding agent, Midjourney gets an image prompt, Flow gets shot language, Suno gets a style line, and Slack gets the message itself.

| said in Cursor (Unity project) | pasted |
|---|---|
| um so the jump feels super floaty, like he just hangs up there forever, and the landing is kind of meh, fix it | The jump feels floaty and the player hangs at the top too long, and the landing feels meh. Make the jump feel snappier and weightier and give the landing more impact, using the game-feel options that fit: a faster fall than rise, variable jump height, a landing squash or dust puff, and a satisfying landing sound. Keep the rest of the platformer mechanics unchanged and play-test the result before marking it done. |

More real before/after pairs, with timings for four models: [`evals/ab-v2.md`](evals/ab-v2.md).

Measured on the same 22 requests (Cerebras `gpt-oss-120b`, reasoning low): median 465 ms model time, p90 577 ms including the check's retry, 0 of 22 failing the check on the first pass. Full numbers and method: [`engine/REPORT.md`](engine/REPORT.md).

## Modes

| mode | what it does |
|---|---|
| **Unslop** | Cleans up your words. Nothing added. |
| **Cracked** (default) | Says it like an expert: your intent plus the terms people in that field use. |
| **Tryhard** | The full detailed version, for big jobs. |

Switch in Settings.

## Packs

What it knows lives in [`packs/`](packs): plain markdown, one file per field. Built in: coding, web design, native UI, game dev, Roblox, image, video, music, writing, agents, plus target packs for coding agents, chat, image, video and music tools.

A pack is frontmatter plus a few sections. The vibe dictionary maps what people say to what experts say:

```markdown
---
id: roblox
kind: domain
name: Roblox Studio and Luau
triggers: [roblox!, luau!, sword, obby!, "roblox studio"]
apps: [com.roblox.robloxstudio]
---
# Roblox Studio and Luau

## Vibe dictionary
- "sword feels bad" / "make it feel like a real game" -> hit-stop, a hit flash on the target, knockback, a punchy hit sound

## Prompt skeleton
Say what the player sees now and what they should feel, in game-feel words.

## Anti-slop
- extra systems the user didn't ask for: leaderboards, shops, pets
```

**Add or override a pack:** drop a `.md` file in `~/.config/sloptranslate/packs/`. A file with the same `id` as a built-in pack replaces it; a new `id` adds a field. The full format (trigger weights, subject-tagged rows, target packs) is in [`engine/REPORT.md`](engine/REPORT.md#pack-format-for-the-pack-writers).

Pull requests with new packs are welcome. Run the eval before and after (`slop eval`) and include the diff.

## Build from source

You need Xcode Command Line Tools (`xcode-select --install`) with the macOS 26 SDK, and Rust (`rustup`).

```sh
git clone https://github.com/slopTranslate/slopTranslate
cd slopTranslate
(cd engine && cargo build --release)   # libslopcore.a + the slop CLI
make -C app identity                   # optional, once: a local signing identity so permissions survive rebuilds
make -C app                            # builds app/build/slopTranslate.app
make -C app run
```

Without the engine built, the app falls back to a simpler Swift path. To package a DMG: `app/scripts/make-dmg.sh app/build/slopTranslate.app dist/`.

There's also a terminal tool that shares the engine:

```sh
echo "make the jump less floaty" | engine/target/release/slop
engine/target/release/slop --app midjourney "cozy cafe at night"
engine/target/release/slop score "um so like the jump is kinda floaty"   # filler score, no API call
```

## Privacy

- Speech is turned into text on your Mac by Apple's on-device model. No audio leaves the machine.
- Each prompt is one request from your Mac to the provider you chose, with your own key. It carries what you said, the app name, the window title and any selected text.
- No account, no analytics, no server of ours.
- No file access by default. Reading a project's settings files (package.json and friends) for context is a switch in Settings, off until you turn it on.
- The key is stored in `~/.config/sloptranslate/key` with owner-only permissions.
- Password fields are skipped, and pasted text is marked so clipboard managers ignore it.

## License

[MIT](LICENSE). Nothing is for sale.
