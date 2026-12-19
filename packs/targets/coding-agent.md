---
id: coding-agent
kind: target
name: Coding agent (Claude Code, Cursor, Codex, Copilot, Roblox Studio Assistant)
apps: [com.todesktop.230313mzl4w4u92, com.microsoft.vscode, com.microsoft.vscodeinsiders, com.vscodium, com.exafunction.windsurf, dev.zed.zed, dev.zed.zed-preview, com.apple.dt.xcode, com.jetbrains.*, com.google.android.studio, com.apple.terminal, com.googlecode.iterm2, com.mitchellh.ghostty, dev.warp.warp-stable, dev.warp.warp, net.kovidgoyal.kitty, org.alacritty, com.github.wez.wezterm, co.zeit.hyper, com.roblox.robloxstudio, com.unity3d.unityeditor5.x, com.unity3d.unityhub, org.godotengine.godot, com.epicgames.unrealeditor, bolt.new, lovable.dev, v0.dev, v0.app, replit.com, github.com]
apps_if_coding: [com.anthropic.claudefordesktop, com.openai.chat, com.openai.codex]
---
# Target: coding agent

## Prompt skeleton
The agent reads the prompt once and works in the repo. Plain prose, imperative, addressed to the agent, in the user's voice ("my", "I").

Fix / engineering (bug, slowness, refactor, wiring):
1. The goal in one sentence with the precise terms.
2. The evidence the user gave: observed vs expected, error text verbatim in backticks, the file, route or selection.
3. The approach only where order matters: reproduce and root-cause a bug before fixing; measure slowness first; a refactor keeps behavior; a big or vague change starts with a short plan for my OK.
4. One scope-fence line fitted to the task.
5. One check the agent can run or see, and ask it to show the result.

Create / taste (UI look, animation, game feel, new screen):
A creative brief in 1-4 sentences: what it is and the feel, the reference's real traits, the standout moment if implied, 2-4 named patterns to avoid, what to keep. Trust the agent with the implementation. For an open-ended look, ask it to propose 2-3 directions first. Ask it to look at its result (screenshot, play-test) before saying it's done.

A short request stays 1-3 lines. No `Context:` / `Requirements:` / `Done when:` labels.

## Anti-slop
- No role line, no "follow best practices" or "write clean code": say the specific thing.
- Name files, functions or scripts only if the user said them or the context shows them.
- Code identifiers and error messages stay verbatim in backticks.
- No new tests, docs or refactors unless asked; a bug fix may add one regression test.
