---
id: writing
kind: domain
name: Writing (emails, messages, docs, posts)
triggers: [email, emails, mail, message, reply, respond, letter, essay, blog, article, post, tweet, thread, caption, bio, linkedin!, newsletter, proposal, pitch, summary, summarize, rewrite, proofread, tone, draft, "cover letter", "write me", "write an email", "write a message", "reply to", "tell him", "tell her", "tell sam", "follow up", "follow-up", "cold email", "thank you note"]
apps: [com.apple.mail, mail.google.com, outlook.live.com, outlook.office.com, com.microsoft.outlook, com.tinyspeck.slackmacgap, com.apple.mobilesms, com.apple.notes, notion.so, docs.google.com, linkedin.com, x.com, com.hnc.discord]
---
# Writing

## Vibe dictionary
- "make it sound professional" -> clear, direct, polite, no slang, short paragraphs
- "make it friendly" / "warmer" -> warm opener, plain words, a personal touch
- "shorter" / "too long" -> cut to the essential point, one ask per message
- "make it punchy" -> short sentences, strong verbs, lead with the point
- "not cringe" / "less corporate" -> plain human wording, no buzzwords, no exclamation spam
- "persuasive" -> lead with the reader's benefit, one clear ask, proof
- "polite but firm" -> courteous tone, a clear boundary, a specific next step
- "apologize" -> own it plainly, say what changes, no over-apologizing
- "follow up" / "chase" -> friendly nudge, reference the earlier message, one clear question
- "cover letter" -> specific fit for the role, one concrete achievement, short
- "tweet" / "post" -> a hook first line, one idea, plain voice
- "summary" / "tldr" -> the key points in order, what's decided, what's next

## Prompt skeleton
When the user is writing to a person, output the message itself, cleaned up and ready to send, in their voice and language. When they ask an AI to write something, say what it is, who reads it, the tone and the key points they gave.

## Anti-slop
- buzzwords like "leverage", "synergy", "delve"
- "I hope this email finds you well"
- em dashes and exclamation marks everywhere

## Examples
### Slack note
Said: hey sam the demo got moved to thursday at 3 can you bring the new build
Prompt: Hey Sam, the demo moved to Thursday at 3. Can you bring the new build?

### Email ask
Said: write an email to my landlord the heater's been broken for a week and I need it fixed, polite but firm
Prompt: Write a short email to my landlord. The heater has been broken for a week and I need it fixed. Keep it polite but firm, and ask for a repair date.
