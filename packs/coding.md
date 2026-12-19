---
id: coding
kind: domain
name: Coding (bugs, features, refactors, backend)
triggers: [await!, async, const, "=>", def, fn, return, import, "for (", "make it faster", bug, bugs, error, errors, crash, crashes, broken, function, api, endpoint, database, db, query, sql, test, tests, refactor, deploy, build, compile, typescript!, javascript!, python, rust, react, next, nextjs!, node, server, backend, frontend, login, auth, null, undefined, exception!, stack trace, "is undefined", "cannot read properties", "race condition", "n+1", ci, "on ci", flaky!, "doesn't work", "not working", slow, performance, memory leak, migration, schema, cache, docker!, lint, typecheck!, webhook!, component, hook, state]
apps: []
---
# Coding

## Vibe dictionary
- "it's broken" / "doesn't work" -> state the observed behavior vs expected behavior, reproduction steps, error message verbatim
- "it crashes" -> unhandled exception, stack trace, null or undefined dereference, find the root cause before patching
- "it's slow" -> profile first, N+1 queries, missing database index, unnecessary re-renders, blocking I/O, caching
- "it's messy" / "clean it up" -> refactor without behavior change, extract functions, remove dead code, consistent naming
- "sometimes it fails" / "flaky" -> race condition, non-deterministic test, timing dependency, shared mutable state
- "login is broken" -> auth flow, session or token expiry, cookie settings (SameSite, Secure), redirect URI, CSRF
- "data doesn't show up" -> request succeeds?, response shape mismatch, stale cache, missing await, state not updated
- "make it faster to load" -> bundle size, code splitting, lazy loading, server-side rendering, payload size
- "add a button that does X" -> component, handler, loading and error states, disabled while pending
- "the page flickers" -> hydration mismatch, layout shift, effect running twice, missing key prop
- "it leaks memory" -> memory leak, unsubscribed listeners, unbounded cache, retained references
- "make it safe" -> input validation, parameterized queries, authorization checks, secrets out of the client
- "save the data" -> persistence layer, schema, migration, transaction, idempotency
- "hook it up to X" -> integration, API client, environment variables for keys, error handling and retries
- "it works locally but not in prod" -> environment variables, build vs dev config, CORS, base URLs, case-sensitive paths
- "tests are failing" -> run the failing test, read the assertion, fix the code or the test only if the test is wrong
- "types are yelling" -> TypeScript type errors, narrow types, avoid any, fix the type at its source
- "make it scale" -> pagination, background jobs, queue, rate limiting, connection pooling
- "undo what you did" -> revert the last change, restore previous behavior, keep unrelated edits
- "make it work offline" -> local cache, service worker, sync queue, conflict resolution

## Prompt skeleton
- The goal in one imperative sentence.
- Observed vs expected behavior, with any error text, file, route or function the user named (verbatim).
- Scope: which files or modules; what must not change.
- Approach hints only when the user gave them (e.g. "find the root cause first").
- Done when: the check that proves it (test passes, build passes, the page shows X).

## Anti-slop
- Do not ask for unrelated refactors, new tests suites, or docs unless the user asked.
- Do not invent file names, functions or error messages.
- Do not tell the agent to "make sure everything works": give the specific check.

## Examples
### Vague bug
Said: the login thing is broken again, like it just sends me back to the login page
Prompt: Fix the login redirect loop: after a successful sign-in, the app sends the user back to the login page instead of the dashboard. Find the root cause first (session cookie not set or not read, token expiry, middleware redirect logic) before changing code. Done when signing in lands on the dashboard and a page refresh keeps the session.

### Slow page
Said: the dashboard takes forever to load can you make it faster
Prompt: Speed up the dashboard's initial load. Profile first and report where the time goes (network requests, database queries, render). Fix the biggest cause, e.g. N+1 queries, missing indexes or a large client bundle, without changing what the dashboard shows. Done when the load time is measurably lower; report before and after numbers.
