---
id: writing
kind: domain
name: Writing (emails, messages, docs, posts)
triggers: [email, emails, mail, message, reply, respond, letter, essay, blog, article, post, tweet, thread, caption, bio, linkedin!, newsletter, proposal, pitch, summary, summarize, rewrite, proofread, tone, draft, "cover letter", "write me", "write an email", "write a message", "reply to", "tell him", "tell her", "tell sam", "follow up", "follow-up", "cold email", "thank you note"]
apps: [com.apple.mail, mail.google.com, outlook.live.com, outlook.office.com, com.microsoft.outlook, com.tinyspeck.slackmacgap, com.apple.mobilesms, com.apple.notes, notion.so, docs.google.com, linkedin.com, x.com, com.hnc.discord]
---
# Writing

## Vibe dictionary
- "don't sound desperate" / "not needy" -> confident, low-pressure tone, one clear ask, easy to say no, no over-thanking or apologizing
- "professional" -> clear subject line, purpose in the first sentence, short paragraphs, specific next step
- "friendly" / "casual" -> conversational, contractions, warm opener, no corporate phrases
- "polite but firm" -> state the fact and the needed action, a deadline or date, no hedging
- "short" / "quick" -> under 100 words, one ask, no preamble
- "cold email" / "reach out" -> specific hook tied to how you know them, one-line value, one low-friction ask (a 15-minute call or a link)
- "follow up" / "they didn't answer" -> brief reference to the last message, one new piece of value or context, same single ask
- "met them at" -> name the shared moment in the first line
- "show my demo" / "pitch" -> one-sentence what it is and who it's for, one proof point if given, ask for a short call or a link view
- "say no nicely" / "decline" -> thank, decline clearly in one sentence, optional alternative, no long excuses
- "apologize" -> own it in one sentence, what happened, what changes, no over-explaining
- "ask for a raise" / "negotiate" -> concrete contributions, the specific ask, a proposed time to talk
- "complaint" -> facts with dates, the impact, the resolution wanted, a response date
- "thank you note" -> one specific thing they did and its effect
- "make it sound better" / "fix my writing" -> keep meaning and voice, tighten sentences, cut filler, fix grammar, show the edited text only
- "make it shorter" -> cut by about half, keep every fact and the ask
- "less formal" / "less stiff" -> plain words, contractions, shorter sentences
- "more confident" -> remove hedges ("just", "I think", "sorry to bother"), active voice
- "summarize" -> key points first, decisions and action items with owners, one-line takeaway
- "linkedin post" -> hook in the first line, short paragraphs, one concrete story or number, no hashtag spam, no emoji walls
- "tweet" / "thread" -> one idea per post, concrete first line, under 280 characters each
- "bio" -> who, what, one proof point, third or first person as asked
- "doc" / "write up" -> audience and purpose first, headings, decisions and open questions, no filler
- "cover letter" -> the role, two concrete matches between experience and the job, a closing ask
- "sounds like ai" / "too robotic" -> plain verbs, varied sentence length, no "delve", "elevate", "seamless", "I hope this finds you well"

## Prompt skeleton
- Asking an AI to write: "Write <type> to <who> so that <desired action>." Then the user's facts verbatim, tone in precise words, length, and "use [placeholders] for missing names, dates and links".
- Language: the one the user spoke, unless they named another.
- Dictating a message to a person: output the message itself, in the user's voice, ready to send.

## Anti-slop
- Use only the facts the user gave; placeholders for the rest, never invented names, numbers or claims.
- No "I hope this email finds you well", "excited to", "leverage", "delve", emoji or hashtags unless asked.
- One version unless the user asked for options.

## Examples
### Landlord email
Said: write an email to my landlord that the heater is broken and it's been a week
Prompt: Write a short, polite but firm email to my landlord: the heater has been broken for a week and I need it repaired. Ask when the repair can happen and request a date in writing. Under 120 words; use [placeholders] for names and my address.

### Dictated message
Said: tell Maria I'm running ten minutes late, start without me
Prompt: Hey Maria, I'm running ten minutes late. Start without me.
