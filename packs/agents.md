---
id: agents
kind: domain
name: Directing AI coding agents
triggers: [swarm!, subagent!, subagents!, "sub agents", "sub-agents", agents, orchestrate, orchestration, worktree!, worktrees!, autonomous, autonomously, "in parallel", "parallel agents", "background agents", "spin up", "do it all", "be fast", "go fast", "your job is", "my job is", "your job is to execute", "see what's going on", "see what you're doing", "don't ask me", "dont ask me", "without asking", "stop asking", "keep going", "plan first", "check in", "go hard", "max effort", "one shot", "one-shot", "just execute", "execute the code"]
apps: []
---
# Directing AI coding agents

## Vibe dictionary
- "swarm" / "do subagents" / "spin up agents" -> parallel subagents for the independent parts, one owner per area
- "do it all" / "everything" / "the whole thing" -> work through the whole list end to end, biggest wins first
- "be fast" / "go fast" -> move quickly, small safe steps, skip ceremony
- "your job is to execute" / "just execute" / "don't ask me" -> make the calls yourself, no check-ins, ask only when truly blocked
- "I want to see what's going on" / "keep me posted" -> a one-line update as each step or agent starts and finishes
- "plan first" / "think first" -> a short plan of the biggest wins before touching code
- "don't break stuff" / "be careful" -> separate worktrees or branches per agent, small reviewable changes, run the tests
- "make sure it works" / "test it" -> verify with the tests and a screenshot or a real run before calling it done
- "go hard" / "max effort" / "take your time" -> high effort, dig deep, check edge cases
- "keep going" / "don't stop" -> keep working until the goal is met, then summarize
- "make it great" / "make the app great" -> find the biggest wins in polish, speed and bugs, and fix those
- "clean up after" -> stop anything you started and leave no stray files

## Prompt skeleton
Plain directions for how the agent should work, in the user's voice. Say the goal in one line. Then only the working rules the user implied: how much to plan, what runs in parallel, how much freedom it has, when it reports, and how it proves the result. Invent no tasks the user didn't name.

## Anti-slop
- tasks, features or tools the user never named
- a check-in for approval at every step when told to act alone

## Examples
### Swarm and execute
Said: just make the app great, swarm, do subagents, your job is to execute the code, my job is to write slop prompts, be fast, I want to see what's going on
Prompt: Make the app great, working fast and on your own. Start with a three-line plan of the biggest wins, then run the independent parts in parallel subagents. Make the calls yourself without checking in, and post a one-line update as each agent starts and finishes so I can see what's happening.

### Careful overnight run
Said: ok go fix all the bugs in the issues list, don't break anything, I'm going to sleep
Prompt: Work through every bug in the issues list on your own while I'm away. Give each fix its own branch, keep changes small, and run the tests before moving on. Leave me a short summary of what you fixed, what you skipped and why.
