<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-white.svg">
    <img src="brand/wordmark.svg" alt="slopTranslate" width="420">
  </picture>
</p>

<h3 align="center">You write the slop. We do the rest.</h3>

<p align="center">
Hold <b>Fn</b>. Say what you want, however it comes out. Let go.<br>
An expert prompt lands in the app you're in: Claude Code, Cursor, ChatGPT, Midjourney, Suno, anything with a text box.
</p>

<p align="center"><img src="docs/demo.gif" alt="A sloppy spoken line: the filler drips away and an expert prompt types in" width="720"></p>

<p align="center">
Free and MIT. A Mac menu bar app in Swift with a Rust engine. Your words are heard on your Mac, and you bring your own AI key.<br>
<a href="https://sloptranslate.com">sloptranslate.com</a>
</p>

---

## Say it like this. Get this.

Every row is real output from the shipped engine (`gpt-oss-120b` on Cerebras), copied from [`evals/round2-runs`](evals/round2-runs). The time is from letting go of Fn to the finished prompt.

**Streaming a Roblox game, in Roblox Studio** · 259 ms
> 🎙 *yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad*

> My sword hits register nothing. Make combat feel impactful using the usual game-feel tools that fit: hit-stop, a hit flash on the target, knockback, a punchy hit sound, a clear swing animation, a small camera shake. Leave all other sword behavior unchanged. Test it in Play mode, with two players when it's multiplayer, before you call it done.

Chat, bro and "it's so bad" twice all drip away. What's left is the problem plus the six things a game-feel designer would reach for.

**Streaming a vibe-coding session, in Claude Code** · 338 ms
> 🎙 *just make the app great, swarm, do subagents, your job is to execute the code, my job is to write slop prompts, be fast, I want to see what's going on*

> Make the app great by finding the biggest wins in polish, speed, and bugs and fixing those. Run parallel subagents for independent parts, assigning one owner per area, and work through the whole list end to end with the biggest wins first. Move quickly in small safe steps, skip ceremony, and execute calls yourself, asking only if truly blocked. Post a one-line update when each subagent starts and when it finishes.

**A landing page, in Cursor** · 797 ms
> 🎙 *ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place*

> Redesign the hero section to feel premium and in the spirit of Linear, using restraint, generous whitespace, considered typography, and a single accent color. Align the buttons into a clear hierarchy with one primary and one secondary style, shared size, and grid-aligned placement. Keep the existing content and functionality unchanged. Check it in the browser at phone and desktop width before you call it done.

**Changing your mind halfway, in Cursor** · 391 ms
> 🎙 *make the navbar sticky and blurry, actually no not blurry, just solid black when you scroll down*

> Make the navbar become sticky and switch its background to solid black when the page is scrolled. Keep all other styles and content unchanged. Check it in the browser at phone and desktop width before you call it done.

**A bug, in the terminal** · 409 ms
> 🎙 *the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure*

> After I log in, the app sends me straight back to the login page. Find the root cause and fix the redirect loop without altering any other authentication behavior, and run the failing case to show the result before you call it done.

Your guess about the cookie is dropped on purpose. The agent can read the code and you can't see it from here, so it gets the symptom and finds the cause itself.

**Game feel, in Cursor** · 424 ms
> 🎙 *the movement feels kinda stiff, I want it more like hollow knight you know, tight and responsive, but the dash is fine leave the dash*

> The movement feels stiff; make it tight and responsive like Hollow Knight, adding a little acceleration, easing, and anticipation before big moves. Keep the dash unchanged. Playtest it and tell me how it feels before you call it done.

**A song, in Suno** · 778 ms
> 🎙 *make a song that sounds kinda like daft punk, like french house, robot vocals, about driving at night, upbeat*

> french house, upbeat, robotic vocals, bright synths, driving tempo

Suno's style field wants tags, so it gets tags.

**Speaking Russian, in Telegram's AI helper** · 319 ms
> 🎙 *напиши короткий пост в телеграм про запуск моего приложения, оно переводит голос в промпты, без пафоса*

> Write a short Telegram post in Russian announcing my app that converts voice to prompts. Keep the tone straightforward and avoid hype.

**A message to a person, in Slack** · 280 ms
> 🎙 *hey um tell Sam that the demo is moved to Thursday at 3, and he should bring the new build, thanks*

> Hey Sam, the demo has been moved to Thursday at 3. Please bring the new build. Thanks.

In a chat app it writes the message itself.

## Does it actually help?

We don't grade our own homework. Each round of changes is run on the same saved requests, then a reviewer that didn't write the engine compares old and new output blind, without knowing which is which.

| | new wins | old wins | tie |
|---|---|---|---|
| Latest round, all 56 requests | **28** | 20 | 8 |
| The 23 requests written before any tuning | **13** | 8 | 2 |

The median is about 0.38 s from letting go to the finished prompt, and about 2,300 tokens a request, which is around a tenth of a cent. Every output and the blind verdicts are in [`evals/round2-runs`](evals/round2-runs).

## How it works

1. **Hold Fn and talk.** Apple's on-device speech model writes your words live in a small pill at the bottom of the screen. No audio leaves your Mac.
2. **Let go.** The filler (um, like, bro, chat) is struck through and drips off the pill. The Rust engine works out four things in under a millisecond:
   - which app you're in
   - which field this is (web design, coding, game dev, Roblox, native apps, writing, image, video, music, agents)
   - what kind of ask it is (fix, tweak, redesign, build, question, message)
   - which expert words fit what you said
3. **One model call** to your provider writes a short brief. It says what you want, the expert words that change the result, what to leave alone, and one check the tool can actually run.
4. **A local check runs before the paste.** It catches made-up facts, file names you never said, implementation details, a reference that got dropped, and the wrong language. When something fails, it retries once.
5. **Paste.** The prompt goes into the field you were in, and your clipboard is put back. Fn+Z within 10 seconds swaps in your own words. Esc cancels.

## Modes

| mode | what it does |
|---|---|
| **Unslop** | Cleans up your words. Nothing added. |
| **Cracked** (default) | Says it like an expert: your intent plus the words people in that field use. |
| **Tryhard** | The full detailed version, for big jobs. |

## For streamers

<p align="center"><img src="docs/streamer-overlay.png" alt="Streamer mode: what you said, slop struck through, next to what the AI got" width="640"></p>

Say *"chat, watch this"* and Streamer mode unlocks. It's a clean window you can add to OBS. Chat sees what you said, with the slop struck through, right next to what the AI actually got. Talk to chat mid-sentence ("yo chat", "bro", "look at this") and it drips away like any other filler.

<p align="center"><img src="docs/egg-chat.png" alt="chat can't hear you. I can." width="520"></p>

Every week there's a **Slop Report**: how much slop you said, your most-used filler, and how many prompts you made. It's a card made to be screenshotted and posted.

<p align="center"><img src="docs/slop-report.png" alt="The weekly Slop Report card" width="360"></p>

## The app

<p align="center"><img src="docs/app-home.png" alt="The slopTranslate window: Home, History, Slop Report, Settings, Setup" width="720"></p>

One window holds Home, History, Slop Report, Settings and Setup. It only asks for **Microphone** and **Accessibility**, and it reads no files by default. Any OpenAI-compatible provider works: Cerebras is the default, and Groq, OpenRouter, OpenAI, Ollama, LM Studio and your own server also work. Add a second key and a rate limit never costs you a prompt.

## Install

Needs macOS 26 on Apple silicon.

1. Download the DMG from [Releases](https://github.com/slopTranslate/slopTranslate/releases/latest), open it and drag slopTranslate to Applications.
2. Open it. The setup asks for **Microphone** (to hear you) and **Accessibility** (to paste into other apps).
3. Paste an API key. [Cerebras](https://cloud.cerebras.ai) with `gpt-oss-120b` is the fastest setup we measured.
4. Hold Fn and talk.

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
