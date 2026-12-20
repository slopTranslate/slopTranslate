---
id: coding
kind: domain
name: Coding (bugs, features, refactors, performance, backend, data)
triggers: [await!, async, const, "=>", def, fn, return, import, "for (", bug, bugs, error, errors, crash, crashes, crashing, broken, fix, function, api, endpoint, database, db, query, sql, test, tests, refactor, deploy, compile, typescript!, javascript!, python, rust, react, nextjs!, node, server, backend, frontend, login, logout, signup, auth, password, form, forms, submit, null, undefined, exception!, cookie, session, redirect, cors!, webhook!, docker!, typecheck!, lint, migration, schema, cache, slow, performance, "make it faster", "stack trace", "is undefined", "cannot read properties", "race condition", "n+1", "on ci", flaky!, "doesn't work", "not working", "stopped working", "button doesn't work", "nothing happens", "memory leak", "white screen", "blank page", "500 error", "works locally"]
apps: []
---
# Coding

## Vibe dictionary
- "logs me in and sends me back" / "login loop" -> redirect loop after login, the session doesn't stick
- "login is broken" / "can't log in" -> sign-in fails, say what the user sees and when
- "this is slow" / "make it faster" / "takes forever" -> slow at scale, measure first, show before and after timing
- "white screen" / "blank page" -> blank page on load, read the console error first
- "button does nothing" / "nothing happens" -> click has no visible effect and no error shown
- "it crashes" / "it dies" -> crash, with the steps that trigger it and the error text
- "sometimes fails" / "random errors" / "flaky" -> intermittent failure, reproduce it reliably first
- "works locally but not in prod" / "works on my machine" -> environment-specific failure, compare the two environments
- "broke after the update" / "it used to work" -> regression, find the change that broke it
- "data is wrong" / "numbers don't add up" -> incorrect results, a concrete example of expected versus actual
- "form doesn't submit" -> submission fails silently, show what the user sees
- "memory keeps growing" / "gets slower over time" -> leak, degradation over time
- "code is messy" / "clean this up" -> refactor that keeps behavior the same
- "add a feature" / "make it do" -> the behavior the user described, nothing more
- "make it secure" -> the specific risk the user means, ask if unclear
- "make sure it works" / "test it" -> run it and show how you checked

## Prompt skeleton
For a bug: what happens, what should happen, and when, as the user told it. Error text verbatim in backticks. Ask the agent to find the root cause, fix it, and show how it checked. No guessed causes, no prescribed fix. For a feature: the behavior in plain words and what stays untouched. Reference code only if the user said it or selected it.

## Check
Run the failing case or the tests and show me the result before you call it done.

## Anti-slop
- new abstractions, dependencies or refactors nobody asked for
- tests and docs bolted onto a one-line fix

## Examples
### Login loop
Said: the login thing is broken again, it logs me in and then sends me straight back to the login page, I think it's the cookie thing maybe
Prompt: After I log in, the app sends me straight back to the login page. Find the root cause and fix it so I stay logged in, and show me how you checked it.

### Slow with selection
Said: this is so slow when there's a lot of orders
Prompt: The selected code gets very slow when there are a lot of orders. Make it fast at that scale without changing what it returns, and show me the before and after timing.
