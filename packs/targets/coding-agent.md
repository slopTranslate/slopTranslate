---
id: coding-agent
kind: target
name: Coding agent (Claude Code, Cursor, Codex, Copilot)
apps: [com.todesktop.230313mzl4w4u92, com.microsoft.vscode, com.microsoft.vscodeinsiders, com.vscodium, com.exafunction.windsurf, dev.zed.zed, dev.zed.zed-preview, com.apple.dt.xcode, com.jetbrains.*, com.google.android.studio, com.apple.terminal, com.googlecode.iterm2, com.mitchellh.ghostty, dev.warp.warp-stable, dev.warp.warp, net.kovidgoyal.kitty, org.alacritty, com.github.wez.wezterm, co.zeit.hyper, bolt.new, lovable.dev, v0.dev, v0.app, replit.com, github.com]
apps_if_coding: [com.anthropic.claudefordesktop, com.openai.chat, com.openai.codex]
---
# Target: coding agent

## Prompt skeleton
A coding agent reads the prompt once and acts on the repo. Shape the output like this (drop any part that would be empty; a one-line request stays one to three plain lines with no headings):

<goal, one imperative sentence>

Context: <only facts the user gave or the context block shows: stack, file, route, error text, selected code>
Requirements:
- <precise, testable bullets using the domain's expert terms>
Constraints: <what must not change, scope limits the user said>
Done when: <the observable check: test, build, page state, play-test>
Assumption: <one line, only if you had to choose>

## Anti-slop
- No "You are an expert software engineer" role line; agents do not need it.
- No "make sure to follow best practices" or "write clean code": say the specific thing.
- Do not tell the agent which files to edit unless the user named them or the selection shows them.
- Keep error messages and code identifiers verbatim in backticks.
