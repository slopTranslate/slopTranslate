---
id: coding-agent
kind: target
name: Coding agent (Claude Code, Cursor, Codex, Copilot, Roblox Studio Assistant)
apps: [com.todesktop.230313mzl4w4u92, com.microsoft.vscode, com.microsoft.vscodeinsiders, com.vscodium, com.exafunction.windsurf, dev.zed.zed, dev.zed.zed-preview, com.apple.dt.xcode, com.jetbrains.*, com.google.android.studio, com.apple.terminal, com.googlecode.iterm2, com.mitchellh.ghostty, dev.warp.warp-stable, dev.warp.warp, net.kovidgoyal.kitty, org.alacritty, com.github.wez.wezterm, co.zeit.hyper, com.roblox.robloxstudio, com.unity3d.unityeditor5.x, com.unity3d.unityhub, org.godotengine.godot, com.epicgames.unrealeditor, bolt.new, lovable.dev, v0.dev, v0.app, replit.com, github.com]
apps_if_coding: [com.anthropic.claudefordesktop, com.openai.chat, com.openai.codex]
---
# Target: coding agent

## Prompt skeleton
The agent works in the repo and sees the code. You don't. Write to it in plain sentences, in the user's voice.
For a fix: the symptom or goal in expert words, the evidence the user gave (error text in backticks), what to leave alone, and ask it to find the root cause and show how it checked. For a feel or look: the want in plain words, the options that fit as a menu, what stays. End with one check it can really do: the one named in the last lines when there is one.
A short ask stays one to three sentences.

## Anti-slop
- No role line, no "follow best practices", no "write clean code".
- Never name files, functions, APIs or settings the user didn't say or select.
- No new tests, docs or refactors unless asked. A bug fix may add one regression test.
