---
id: coding-agent
kind: target
name: Coding agent (Claude Code, Cursor, Codex, Copilot, Roblox Studio Assistant)
apps: [com.todesktop.230313mzl4w4u92, com.microsoft.vscode, com.microsoft.vscodeinsiders, com.vscodium, com.exafunction.windsurf, dev.zed.zed, dev.zed.zed-preview, com.apple.dt.xcode, com.jetbrains.*, com.google.android.studio, com.apple.terminal, com.googlecode.iterm2, com.mitchellh.ghostty, dev.warp.warp-stable, dev.warp.warp, net.kovidgoyal.kitty, org.alacritty, com.github.wez.wezterm, co.zeit.hyper, com.roblox.robloxstudio, com.unity3d.unityeditor5.x, com.unity3d.unityhub, org.godotengine.godot, com.epicgames.unrealeditor, bolt.new, lovable.dev, v0.dev, v0.app, replit.com, github.com]
apps_if_coding: [com.anthropic.claudefordesktop, com.openai.chat, com.openai.codex]
---
# Target: coding agent

## Prompt skeleton
The agent reads the prompt once and acts on the repo. Plain text, imperative, in this order, dropping any part the request gives nothing for:
1. The goal in one sentence: what is wrong or wanted, with the precise terms.
2. Evidence the user gave: observed vs expected behavior, error text verbatim in backticks, the file, route, script or selection.
3. What to do, as prose or 2-5 bullets when there are several parts. Approach only where order matters: a bug is reproduced, root-caused, then fixed; slowness is measured first, the biggest cause fixed, then re-measured; a refactor keeps behavior unchanged; a big or vague feature gets explored first with a plan (file paths) for my OK before editing.
4. Exactly one scope-fence line fitted to the task, e.g. "Keep the change minimal: no unrelated refactors, new dependencies or extra features; mention other issues instead of fixing them."
5. One done-check the agent can run or see (test, typecheck, build, play-test step, screenshot at named widths), and ask it to show the result.
6. `Assumption: ...` only if you chose between readings.
A short request stays 1-3 lines: goal, scope fence, check. No `Context:`/`Requirements:` labels unless there are three or more requirements.

## Anti-slop
- No role line, no "follow best practices" or "write clean code": say the specific thing.
- Name files, functions or scripts only if the user said them or the context shows them.
- Code identifiers and error messages stay verbatim in backticks.
- No new tests, docs or refactors unless asked; a bug fix may add one regression test.
