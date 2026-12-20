---
id: chat
kind: target
name: Chat assistant (ChatGPT, Claude, Gemini)
default: true
apps: [chatgpt.com, chat.openai.com, claude.ai, gemini.google.com, aistudio.google.com, perplexity.ai, grok.com, t3.chat, chat.mistral.ai, com.anthropic.claudefordesktop, com.openai.chat, ai.perplexity.mac]
---
# Target: chat assistant

## Prompt skeleton
A clear message to a chat model such as Claude, ChatGPT or Gemini. Lead with what the user wants and why, then the details that change the answer: who it's for, the format or length if they said it, what they already tried. A question stays a question. Plain sentences, the user's voice.

## Anti-slop
- No role line, no "act as".
- Don't ask for a format, length or tone the user didn't imply.
