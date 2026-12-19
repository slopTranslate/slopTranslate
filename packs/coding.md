---
id: coding
kind: domain
name: Coding (bugs, features, refactors, performance, backend, data)
triggers: [await!, async, const, "=>", def, fn, return, import, "for (", bug, bugs, error, errors, crash, crashes, crashing, broken, fix, function, api, endpoint, database, db, query, sql, test, tests, refactor, deploy, compile, typescript!, javascript!, python, rust, react, nextjs!, node, server, backend, frontend, login, logout, signup, auth, password, form, forms, submit, null, undefined, exception!, cookie, session, redirect, cors!, webhook!, docker!, typecheck!, lint, migration, schema, cache, slow, performance, "make it faster", "stack trace", "is undefined", "cannot read properties", "race condition", "n+1", "on ci", flaky!, "doesn't work", "not working", "stopped working", "button doesn't work", "nothing happens", "memory leak", "white screen", "blank page", "500 error", "works locally"]
apps: []
---
# Coding

## Vibe dictionary
- "broken" / "doesn't work" / "not working" -> observed vs expected behavior, reproduce first, root cause not symptom, regression test for the fix
- "nothing happens when I click" / "button doesn't work" -> click handler not bound, element covered (z-index, pointer-events), disabled state, handler throwing silently, failing request in the Network tab
- "form doesn't submit" / "form is broken" -> submit handler and preventDefault, validation blocking silently, request payload vs server expectations, disabled-while-submitting state
- "login is broken" / "logs me out" / "sends me back to login" -> auth redirect loop, session cookie flags (SameSite, Secure, HttpOnly, domain), token expiry and refresh, middleware or route guard order
- "it crashes" -> stack trace, first application frame, null or undefined dereference, unhandled promise rejection
- "white screen" / "blank page" -> uncaught render error, error boundary, failed chunk import, missing env var; check console and network
- "sometimes fails" / "flaky" / "random" -> race condition, un-awaited async, shared state between tests, time or network dependence; reproduce in a loop, no retries or sleeps as the fix
- "fails only on ci" / "works on my machine" -> environment parity (runtime versions, lockfile, env vars, case-sensitive paths, timezone)
- "used to work" / "broke after" -> regression, git bisect or diff since the last good commit
- "doesn't save" / "data disappears" -> write path succeeded?, uncommitted transaction, stale state overwriting, cache not invalidated
- "shows old data" -> stale cache, revalidation, query keys, CDN or browser cache headers
- "double submit" / "duplicates" -> idempotency key, disable while pending, unique constraint
- "off by one" / "wrong count" -> boundary conditions, inclusive vs exclusive ranges, timezone day boundaries
- "time is wrong" -> store UTC, convert at display, DST, ISO 8601
- "cors error" -> Access-Control-Allow-Origin for the exact origin, preflight OPTIONS, credentials need an explicit origin
- "I don't know what's wrong" -> investigate only: evidence first, 2-3 ranked hypotheses, cheapest test first, ask before fixing
- "slow" / "make it faster" -> measure first (profile, timings), fix the biggest cause, re-measure before and after
- "slow with lots of data" / "query in a loop" -> N+1 queries, batched or joined query, missing index (EXPLAIN ANALYZE), pagination
- "page loads forever" -> network waterfall, TTFB, bundle size, code-splitting, Core Web Vitals (LCP 2.5 s, INP 200 ms, CLS 0.1)
- "laggy ui" / "choppy" -> long tasks over 50 ms, unnecessary re-renders, memoization, list virtualization
- "freezes" / "hangs" -> blocking call on the main thread, deadlock, infinite loop, missing timeout
- "memory keeps growing" -> leak from listeners, timers or subscriptions not cleaned up, unbounded cache; heap snapshot
- "spamming requests" -> debounce, request dedup, AbortController for in-flight requests
- "clean this up" / "refactor" / "it's messy" -> behavior-preserving refactor, baseline tests first, extract functions, early returns, no API changes
- "file is too big" -> split by responsibility, keep the public API stable
- "make it type safe" -> strict mode, remove any, validate at boundaries, no casts
- "add error handling" -> handle at boundaries, surface errors to the user, no swallowed exceptions, retries only for transient errors
- "don't break anything" -> run the full suite before and after, small diff, no behavior change outside scope
- "make the tests pass" -> fix the code, not the tests; no hardcoded expected values; flag a wrong test
- "add login" / "add auth" -> use or extend the existing auth method, password hashing (argon2 or bcrypt), protected routes, logout
- "login with google" -> OAuth 2.0 / OIDC authorization code flow with PKCE, state parameter, callback
- "is it secure" -> parameterized queries, XSS escaping, CSRF, authorization checks per resource, secrets out of code, rate limiting
- "add caching" -> cache key, TTL, invalidation, where it lives
- "live updates" / "real time" -> WebSockets vs SSE vs polling, reconnection
- "pagination" / "infinite scroll" -> cursor pagination, stable sort, empty and last-page states
- "upload files" -> size and type limits, presigned direct upload, progress
- "payments" -> provider webhooks as source of truth, idempotency keys, test mode first
- "numbers don't add up" -> join fan-out, double counting, NULL handling, timezone boundaries
- "last month" -> half-open date range (>= start and < next start), stated timezone
- "add a column" / "change the schema" -> migration with rollback, default and nullability, batched backfill
- "deploy it" -> existing build and deploy commands, env vars and secrets, health check, ask before touching production
- "set up ci" -> PR workflow with install, lint, typecheck, test, build; cached dependencies; pinned action versions

## Prompt skeleton
- Bug: symptom vs expected, error verbatim, where (if known); reproduce, root cause, fix; one regression test.
- Slow: what is slow and when; measure, fix the top cause, re-measure.
- Feature: the capability and who uses it; follow existing patterns; loading, empty and error states if it has UI.
- Refactor: goal; behavior unchanged; baseline tests before and after.
- Data or SQL: the question; real schema, no guessed columns; read-only unless told.

## Anti-slop
- Phrase dictionary terms as checks ("check for an N+1 query"), never as the confirmed cause.
- No added libraries, rewrites, logging or tests beyond one regression test, unless asked.
- Ask before destructive steps (migrations on real data, deletes, force pushes, production deploys).

## Examples
### Dead save button
Said: when I click save nothing happens, no error, nothing
Prompt: Clicking Save does nothing and shows no error. Reproduce it with the console and Network tab open, then check whether the click handler is bound, the button is covered or disabled, or the request fails silently. Fix the root cause with the smallest change and add one regression test. Done when Save persists the change; show the test output.

### Vague slowness
Said: the api is super slow now, make it faster
Prompt: The API has become slow. Measure first: time the slowest endpoints and log their queries, then report the top three costs with numbers. Check for N+1 queries, missing indexes and unpaginated lists, fix the biggest cause only, and re-measure the same way. Responses stay identical.
