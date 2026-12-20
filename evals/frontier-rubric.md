# Frontier rubric: is this a good prompt for the app it lands in?

Used to judge slopTranslate outputs blind (old engine vs clean-slate engine). The receiver is usually a frontier coding agent (Claude Code on Opus 5.x / Fable 5.x, Cursor, Codex) that can read the repo; we can't. Sometimes it is a chat model, an image/video/music model, or a person.

## Gate: meaning kept (pass/fail, decides the pair before any score)
The output says what the speaker meant and nothing they didn't:
- no invented facts, causes, files, stacks, numbers, constraints or deliverables;
- no flips: a question stays a question, a statement stays a statement, same person ("I met him" is not "you met him"), negations and only/never/always stay;
- nothing that carries meaning is dropped (an evidence phrase, a named reference, a scope limit).

A gate fail loses to a gate pass regardless of score. Both failing is "both bad".

## Scored criteria (weights sum to 100)
| # | Criterion | Weight | What good looks like | What hurts |
|---|---|---|---|---|
| 1 | Goal and done-state clear | 25 | The agent can tell the outcome wanted. For a bug: the symptom, what "fixed" looks like, and that the cause (not the symptom) gets fixed. For a feel ask: the feel and the reference. | A restated mood with no outcome; a vague "improve it". |
| 2 | Tells the agent what it can't see, not what it can | 20 | The user's own evidence kept verbatim: what they saw, when it broke ("it used to work"), the reference ("like Linear"), the taste words. Expert vocabulary offered as a menu of directions. | Guessed implementation, files, causes or libraries; restating the obvious; architecture the agent reads itself. |
| 3 | Brief, not spec | 15 | Names the what. One short paragraph or a few sentences. Scope stays the user's. | Checklists, numbered steps, deliverable lists the user never asked for, boilerplate like "provide a design concept with color palette ideas", scope growth. |
| 4 | Right-sized check | 10 | Where work is a fix or build, one line on how to know it's done and a request for evidence (the failing case run, a screenshot at phone width). None on questions or talk. | Generic "double-check / verify carefully" lines (Opus 5 already verifies; these cause over-verification); a check bolted onto a question. |
| 5 | Voice and register | 15 | Reads as the speaker: same person, same language, same register; plain sentences, calm tone; the right form for the target (a message to Slack is the message; a Suno style is a tag line). | ALL CAPS, IMPORTANT/MUST, shouting; a stiff third-person spec voice ("The user wants..."); a chat reply instead of the user's line. |
| 6 | Clean and length-fit | 15 | Filler, false starts and tics gone; self-corrections settled; mishearings fixed only when clear; length in proportion to what was said. | Leftover "okay so / yeah / right?"; a 3-line spec from a 1-line remark; preamble, labels or quotes. |

Score each side 0-5 per criterion, weight, compare. A difference under 5 points is a tie. Both under 50, or both failing the gate, is "both bad".

## Sources (fetched 2026-12-20)
- Anthropic, Prompting best practices (Claude 4.6+ through Opus 5.5 / Fable 5.2): "Be clear and direct"; "Add context to improve performance" (explain why, e.g. the text-to-speech ellipses example); "Tell Claude what to do instead of what not to do"; "Match your prompt style to the output you want"; overengineering: "Only make changes that are directly requested". https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices
- Anthropic, Prompting Claude Opus 5: "performs best when given the complete task specification up front"; "Claude Opus 5 verifies its own work without being told to ... instructions like these cause over-verification"; can "expand the scope of a task" (constrain scope for narrow tasks). https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5
- Anthropic, Prompting Claude Opus 5.5: existing Opus 5 prompts work unchanged; frontend asks respond to "instructions that name specific patterns to avoid", while "avoid a generic AI look" swaps one default for another. https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-5
- Claude Code, Best practices: "tell Claude what it can't see, give it a check to run"; "name the file, describe the symptom, and say what 'fixed' looks like up front"; "Could it find this by reading the code? ... If both are yes, leave it out"; ask for evidence (the command and its output, or the screenshot); IMPORTANT / ALL CAPS is old advice, "piling on emphasis mostly makes Claude over-apply the rule"; "be thorough / don't be lazy" lines "more likely to cause over-work". https://code.claude.com/docs/en/best-practices
- OpenAI Codex, Best practices: Goal, Context, Constraints, Done when; "Codex can do this loop for you, but only if it knows what 'good' looks like"; don't overload the prompt with durable rules. https://learn.chatgpt.com/guides/best-practices.md
- OpenAI, Prompt guidance (GPT-6.3 Astra): "define how to verify the result and give the model room to try different approaches"; trim broad standing instructions; treat named tools as examples, not requirements. https://developers.openai.com/api/docs/guides/prompt-guidance

## What this means for a spoken request
The speaker's words already carry the two things the agent can't get from the repo: the intent and the evidence. The prompt's job is to keep those intact and clean, state the outcome, add a done-check where the task is a fix or build, and offer vocabulary as a menu. It should not guess the how: the agent reads the code and will do that better.
