---
id: asks
kind: domain
name: Asking an agent (explain, review, improve, decide)
triggers: [explain!, "explain it", "explain to me", "explain everything", "explain like", "like i'm five", "like im five", "like i'm 5", "four-year-old!", "four year old!", "five-year-old!", "five year old!", eli5!, "dumb it down", "in simple terms", "simply explain", "no idea what you did", "no idea what you just did", "what did you do", "what you just did", "what did you just do", "what you did", improve!, "make it better", "make them better", "make the prompts better", "can we improve", "anything we can improve", "make it perfect", perfectly!, "best outcome", "best ever", "the best", "is it working", "check if it's working", "check if this is working", "make sure it's working", "is it better", "which is better", "better to", "should i", "pros and cons", compare, "rate limit!", "how much will it cost", "will it use", "how many", "how does it work", "how it works", "doesn't change much", "didn't change anything", "not doing anything", "tell me about", "give me feedback", review]
apps: []
---
# Asking an agent

## Vibe dictionary
- "explain it like I'm five" / "like I'm five" / "like I'm a four-year-old" / "like a four-year-old" / "like a five-year-old" / "like a donkey" / "dumb it down" / "explain it simply" / "simply explain" / "in simple terms" -> plain words, short sentences, one everyday comparison, no jargon, the main point first
- "no idea what you did" / "no idea what you just did" / "what did you just do" / "what did you do" / "explain everything" -> what changed, why it was needed, what it means for me, and what is still left, in plain words
- "make it better" / "improve it" / "can we improve" / "we can improve" / "anything we can improve" / "make the prompts better" / "make them better" -> the weakest spots first with real examples, the fixes ranked by impact, then a before-and-after on the same cases
- "make it perfect" / "work perfectly" / "best outcome" / "the best ever" -> a concrete bar for done (real cases that must pass), test against it, fix what fails, repeat until it passes
- "is it working" / "if this is working" / "if it's working" / "make sure it's working" / "make sure that it's working" -> proof from a real run: the input, what came out, and whether that is right
- "is it better to" / "better to run it" / "which is better" / "should I" -> the options side by side on what matters here (speed, cost, quality, effort), then one clear recommendation
- "will I hit a limit" / "rate limit" / "how much will it cost" / "will it use a lot" / "use much" -> the actual numbers: limits, cost and resource use
- "how does it work" / "what is this" -> the parts and how they connect, step by step
- "doesn't change much" / "didn't change anything" / "not doing anything" -> what you expected next to what happened, with an example
- "give me feedback" / "review it" -> what works, what doesn't, and the most important fix first

## Prompt skeleton
They are asking an agent to explain, check, compare or improve something. Keep the ask in their words. The options say what a great answer contains or how the work proves it is done. Never answer the question yourself.

## Anti-slop
- an answer or opinion instead of their question
- tasks, tools or files they never named

## Examples
### Lost after a long change
Said: ok so I have no idea what you just did, explain it to me like I'm five, and like is there anything we can improve
Prompt: I have no idea what you just did. Explain it to me like I'm five, and tell me if there's anything we can improve. Answer options that fit: plain words and one everyday comparison, what changed and why, what is still left, then the improvements ranked by impact.

### Which way
Said: is it better to like run it locally or on the cloud, will it use a lot
Prompt: Is it better to run it locally or in the cloud? Will it use a lot? Compare both on speed, cost and how much of my machine it uses, then recommend one.
