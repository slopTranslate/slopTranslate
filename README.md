<p align="center"><img src="docs/banner.png" alt="slopTranslate" width="720"></p>

<h3 align="center">You write the slop. We do the rest.</h3>

<p align="center">
Hold <b>Fn</b>. Yap. Let go.<br>
Your words land in Claude Code, Cursor, ChatGPT, Midjourney or Suno, cleaned up, with the one expert line you didn't know to say.
</p>

<p align="center"><img src="docs/demo.gif" alt="A sloppy spoken line: the filler drips away and the prompt types in" width="720"></p>

<p align="center"><a href="https://sloptranslate.com"><b>sloptranslate.com</b></a> · <a href="#get-it">install in one line</a> · free · MIT · Mac</p>

&nbsp;

## Say it like you're live

You don't need to know the words. Say it the way you'd say it to chat.

> *"swarm it. actually no, zerg it."*
>
> *"do the git thing, I don't know what it is, just do that"*
>
> *"stop thinking and start doing, man"*
>
> *"the boss is a zebra mutant centaur double-horned flying bat. cook me a one of one"*
>
> *"my job is to write slop prompts. your job is the code"*
>
> *"make it pop"*

&nbsp;

## What comes out

**🎮 Roblox Studio, mid-stream**

> 🎙 *yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad*

> The sword is so bad; when I hit the guy nothing happens. Make it feel like a real game, actually good. Options for improving the sword feel: hit-stop, a hit flash on the target, knockback, a punchy hit sound, a swing that reads clearly, a small camera shake. Find the root cause and fix it, then test it in Play mode, with two players when it's multiplayer, before you call it done.

Chat and bro are gone, and your words are still yours. You also get six things a game-feel designer would say.

**🤖 Claude Code, agents everywhere**

> 🎙 *bro stop thinking and start doing man. swarm it. actually zerg it. and do the git thing, I don't know what it is, just do that*

> Stop thinking and start doing. Swarm it. Actually zerg it. Do the git thing, I don't know what it is, just do that.
>
> Parallel subagent options that fit: spin up agents for independent parts, one owner per area.

**🔐 Claude Code, a bug at 2 am**

> 🎙 *the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure*

> The login thing is broken again, it logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? Not sure. Find the root cause and fix it, then run the failing case or the tests and show me the result before you call it done.

You keep your hunch, and the agent still goes after the real cause. Everything comes back in about half a second.

&nbsp;

## It reads the room

| you're in | you get |
|---|---|
| Claude Code, Cursor, Codex | your words plus one expert line, and how to check it's done |
| Midjourney, Flow | a real image or shot prompt |
| Suno | a style line |
| Slack, email | the message, cleaned |
| anywhere | *"1, 2, 3"* stays 1, 2, 3 |

&nbsp;

## It hears what you meant

Dictation mishears. slopTranslate reads the whole sentence and fixes the word that doesn't fit:

> 🎙 *you can feel the **taxes** being edited* → you can feel the **texts** being edited
>
> 🎙 ***Kenya** make it more bouncy* → **Can you** make it more bouncy

Fix a word in something it pasted, and it remembers. The next time *"cloud code"* comes out of your mouth, it's **Claude Code**. Your dictionary lives in Settings, where you can add words or delete them.

&nbsp;

## For streamers

<p align="center"><img src="docs/streamer-overlay.png" alt="Streamer mode: what you said, slop struck through, next to what the AI got" width="620"></p>

Say *"chat, watch this"* to unlock Streamer mode. It's a window you drop into OBS: chat sees what you said, with the slop struck through, next to what the AI actually got.

Every week you get a **Slop Report**: how much slop you said, your top filler word, and how many prompts you shipped. It's made to be screenshotted.

<p align="center"><img src="docs/slop-report.png" alt="The weekly Slop Report card" width="320"></p>

&nbsp;

## Three modes

**Unslop** cleans your words and adds nothing. **Cracked**, the default, gives you your words plus the expert line. **Tryhard** adds a short expert brief for big builds.

&nbsp;

## Get it

Paste this in Terminal:

```sh
curl -fsSL https://sloptranslate.com/install | sh
```

It downloads the app, puts it in Applications and opens it. Then:

1. Allow **Microphone** and **Accessibility**.
2. Paste a free key from [Cerebras](https://cloud.cerebras.ai).
3. Hold Fn and yap.

Same line again to update. It needs macOS 26 on Apple silicon. The installer is [`install.sh`](install.sh): short, readable, and it never asks for your password.

<sub>Rather click? Get the zip from <a href="https://github.com/slopTranslate/slopTranslate/releases/latest">Releases</a> and drag the app to Applications. Apple hasn't notarized it yet, so macOS blocks the first open: System Settings › Privacy & Security › <b>Open Anyway</b>, once.</sub>

&nbsp;

## Privacy

Your voice becomes text on your Mac, and no audio leaves it. Each prompt is one request to the AI you picked, with your own key. There's no account, no tracking and no server of ours, and it reads none of your files. When you fix a word in what it pasted, it keeps that word pair on your Mac and nothing else; you can turn that off in Settings.

&nbsp;

<details>
<summary><b>Nerd corner</b>: packs, building from source, the CLI</summary>

&nbsp;

**Packs.** Everything it knows lives in [`packs/`](packs) as plain markdown, one file per field: coding, web, native UI, game dev, Roblox, image, video, music, writing, agents. Each pack has a vibe dictionary that maps what people say to what experts say:

```markdown
- "sword feels bad" / "make it feel like a real game" -> hit-stop, a hit flash on the target, knockback, a punchy hit sound
```

To add or override a pack, drop a `.md` file in `~/.config/sloptranslate/packs/`. The format is in [`engine/REPORT.md`](engine/REPORT.md#pack-format-for-the-pack-writers). Pack pull requests are welcome; run `slop eval` before and after.

**Build from source.** You need Xcode Command Line Tools and Rust.

```sh
git clone https://github.com/slopTranslate/slopTranslate && cd slopTranslate
(cd engine && cargo build --release)
make -C app identity   # once: a local signing identity, so Mic and Accessibility survive rebuilds
make -C app run
```

**Installer knobs.** Put them before `sh`: `SLOP_DIR=~/Applications` installs elsewhere, `SLOP_VERSION=0.1.0` pins a release, `SLOP_NO_OPEN=1` skips opening, `SLOP_REPO=you/fork` installs your fork's release. To ship a release of your own: `cd app && SIGN_ID=- ./scripts/release.sh` builds `release/slopTranslate.zip`, then attach it to a GitHub release.

To make a signed DMG, follow [RELEASE.md](RELEASE.md).

**CLI.**

```sh
echo "make the jump less floaty" | engine/target/release/slop
engine/target/release/slop --app midjourney "cozy cafe at night"
```

</details>

&nbsp;

<p align="center"><a href="LICENSE">MIT</a>. Nothing for sale. Go yap.</p>
