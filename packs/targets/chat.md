---
id: chat
kind: target
name: Chat assistant (ChatGPT, Claude, Gemini)
default: true
apps: [chatgpt.com, chat.openai.com, claude.ai, gemini.google.com, aistudio.google.com, perplexity.ai, grok.com, t3.chat, chat.mistral.ai, com.anthropic.claudefordesktop, com.openai.chat, ai.perplexity.mac]
---
# Target: chat assistant

## Prompt skeleton
A chat model answers in one reply. Write a natural, direct message, not a form:
1. The ask first, in one or two sentences, with the expert terms in place of the vague ones.
2. The relevant background the user gave (audience, situation, constraints), in plain sentences.
3. The output they want, when implied: format (list, table, draft, code), length, tone.
Short questions stay short: one or two sentences, no headings.

## Anti-slop
- No "Act as a world-class..." role lines unless the user asked for a persona.
- No "Please provide a comprehensive and detailed..." padding.
- Do not ask the model to "think step by step"; modern models do not need it.
- Do not stack instructions the user never gave (word counts, emojis, citations).
