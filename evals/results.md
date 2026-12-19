# slop eval: cases.jsonl

15 cases, 0 failed. Model `gpt-oss-120b` at `api.cerebras.ai`, reasoning low, streaming. Run 2026-12-19.

Median first token **390 ms**, median total **455 ms**, median engine 0.43 ms. Timings are wall clock from this machine, one connection reused across cases (case 1 includes the TLS handshake).

| # | note | app | domains | target | first token ms | total ms |
|---|---|---|---|---|---|---|
| 1 | web: cheap-looking hero | cursor | web-design | coding-agent | 390 | 571 |
| 2 | web: janky scroll animation | claude | web-design | coding-agent | 377 | 455 |
| 3 | web: breaks on phone | vscode | web-design | coding-agent | 465 | 544 |
| 4 | game: floaty jump | cursor | game-dev | coding-agent | 585 | 788 |
| 5 | game: weak combat feel | ghostty | game-dev | coding-agent | 517 | 681 |
| 6 | game: camera, expand mode | zed | game-dev | coding-agent | 529 | 585 |
| 7 | coding: login loop | terminal | coding | coding-agent | 352 | 484 |
| 8 | coding: slow dashboard + selection | cursor | coding | coding-agent | 462 | 486 |
| 9 | coding: flaky test, literal mode | iterm | coding | coding-agent | 380 | 382 |
| 10 | image: cozy cafe wallpaper | midjourney | general | image | 318 | 404 |
| 11 | image: product shot (chatgpt) | chatgpt | general | chat | 279 | 300 |
| 12 | video: drone city shot | flow | general | video | 419 | 440 |
| 13 | music: lofi for studying | suno | general | music | 430 | 430 |
| 14 | writing: cold email (Spanish speech) | chatgpt | general | chat | 335 | 416 |
| 15 | writing: dictated note to a person | slack | general | chat | 377 | 393 |

## 1. web: cheap-looking hero

**Said** (app: cursor, mode: sharpen):

> ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place

**Picked:** domains `web-design`, target `coding-agent`

**Translated prompt** (1240 chars):

```text
Refine the hero section to convey a premium feel similar to Linear: increase whitespace around the headline, use a larger display type with tighter letter‑spacing, apply a restrained palette with a single accent color reserved for the primary CTA, and add a subtle secondary button style. Align button hierarchy (primary, secondary) with consistent height, border radius, and hover/active states. 

Context: Next.js project using Tailwind CSS.
Requirements:
- Increase vertical padding and margins to create generous whitespace.
- Use a larger display heading (e.g., `text-5xl` on desktop) with tighter `letter-spacing`.
- Apply a single accent color for the primary CTA; style secondary button with neutral tones.
- Ensure button heights and border‑radius are consistent; define hover, focus, and active states.
- Maintain existing copy and overall layout structure.
Constraints: Do not alter content or overall page layout; preserve existing brand colors except for the new accent on the primary CTA.
Done when: The hero appears spacious with a prominent headline, a clear primary CTA styled with the accent color, a secondary button with a subtle style, and the overall look matches a premium aesthetic on both desktop and mobile widths.
```

**Terms flash:** + larger display type, + generous whitespace, + restrained palette, + button hierarchy

**Timings:** engine 2.01 ms, first token 390 ms, total 571 ms. tokens in 1977 / out 311 (cached in 640)

## 2. web: janky scroll animation

**Said** (app: claude, mode: sharpen):

> the cards when you scroll they like jump in weird and it feels janky, can you make it smoother, um, not too much though

**Picked:** domains `web-design`, target `coding-agent`

**Translated prompt** (612 chars):

```text
Smooth the scroll-triggered card entrance animation.

Context: React app using Framer Motion.

Requirements:
- Animate only opacity and transform (translateY from 12‑16px to 0).
- Duration 250‑350 ms, easing ease‑out.
- Add a short stagger between cards.
- Respect `prefers-reduced-motion` and remove any animation causing layout shift.
- Keep the overall motion subtle, not overly pronounced.

Constraints: Do not add additional animation effects beyond the above.

Done when: Cards enter smoothly on scroll with the specified opacity/transform animation, no jank, and behavior respects reduced‑motion settings.
```

**Terms flash:** + layout shift, + prefers-reduced-motion

**Timings:** engine 0.24 ms, first token 377 ms, total 455 ms. tokens in 1972 / out 214 (cached in 512)

## 3. web: breaks on phone

**Said** (app: vscode, mode: sharpen):

> on my phone the pricing page is totally broken, like the table goes off the screen and the text is tiny, fix that but don't touch desktop

**Picked:** domains `web-design`, target `coding-agent`

**Translated prompt** (806 chars):

```text
Make the pricing page responsive on mobile so the table fits within the viewport and text size is readable.

Context: pricing page; on mobile the table overflows horizontally and text is tiny; desktop layout must remain unchanged.
Requirements:
- Add responsive breakpoints that constrain the table width to the viewport (e.g., max‑width: 100%) and enable horizontal scrolling or stack columns on small screens.
- Increase mobile text size to at least 16 px (or appropriate body size) and ensure line height for readability.
- Ensure no horizontal overflow occurs on mobile viewports.
Constraints: Do not modify desktop styles or layout.
Done when: At a typical mobile width (e.g., 375 px) the table is fully visible without horizontal overflow and text is ≥16 px, while the desktop view appears unchanged.
```

**Terms flash:** + no horizontal overflow, + responsive breakpoints

**Timings:** engine 0.58 ms, first token 465 ms, total 544 ms. tokens in 1967 / out 387 (cached in 896)

## 4. game: floaty jump

**Said** (app: cursor, mode: sharpen):

> um so the jump feels super floaty, like he just hangs up there forever, and the landing is kind of meh, fix it

**Picked:** domains `game-dev`, target `coding-agent`

**Translated prompt** (932 chars):

```text
Make the player's jump feel tighter and the landing more responsive.

Context: Unity C# project, editing `PlayerController.cs` in a platformer.

Requirements:
- Increase fall gravity multiplier to accelerate descent.
- Implement variable jump height by cutting the upward velocity when the jump button is released early.
- Reduce apex hang time (lower the upward velocity threshold before applying increased gravity).
- Expose the gravity multiplier, early‑release cut factor, and apex hang threshold as inspector parameters for tuning.
- Optionally add a short landing lag or coyote time to make the landing feel more solid without altering existing movement code.

Constraints: Do not rewrite the entire movement system; only adjust jump and landing parameters.

Done when: a quick tap produces a short hop and a held press yields a full jump that falls noticeably faster than it rises, and landing feels snappy rather than “meh.”
```

**Terms flash:** + variable jump height, + apex hang time, + coyote time

**Timings:** engine 0.52 ms, first token 585 ms, total 788 ms. tokens in 1948 / out 333 (cached in 896)

## 5. game: weak combat feel

**Said** (app: ghostty, mode: sharpen):

> when I hit the enemies it doesn't feel like anything, there's no oomph, and sometimes I die and I'm like, that wasn't fair, I wasn't even touching him

**Picked:** domains `game-dev`, target `coding-agent`

**Translated prompt** (684 chars):

```text
Add hit impact feedback and adjust collision handling for unfair deaths.  
Context: Godot project Ghostty  
Requirements:  
- Implement a brief hit stop (freeze frame) on enemy hit.  
- Add a short screen shake and a visual hit flash on the enemy sprite.  
- Apply a small knockback force to enemies when hit.  
- Increase player invincibility frames after taking damage and ensure the player hurtbox matches the sprite size (e.g., shrink hurtbox or debug‑draw collision shapes).  
Constraints: Do not modify existing damage logic.  
Done when hits produce a noticeable pause, shake, flash, and knockback, and the player no longer dies from contacts that visually appear out of range.
```

**Terms flash:** + invincibility frames, + screen shake, + hit flash, + hit stop

**Timings:** engine 0.49 ms, first token 517 ms, total 681 ms. tokens in 1944 / out 256 (cached in 896)

## 6. game: camera, expand mode

**Said** (app: zed, mode: expand):

> the camera is super annoying, it kinda lags behind and then snaps, and when you run right you can't see what's coming

**Picked:** domains `game-dev`, target `coding-agent`

**Translated prompt** (937 chars):

```text
Improve the camera behavior: add a dead zone and smooth look‑ahead so the view follows the player with a gentle lag instead of snapping, and extend the forward view when the player runs right to show upcoming terrain.

Context: App: Zed
Requirements:
- Implement a dead‑zone rectangle around the player to prevent camera updates while the player stays within it.
- Add smoothing (e.g., lerp/damping) for camera movement to eliminate abrupt snaps.
- Add a forward look‑ahead offset that increases when the player’s horizontal velocity is positive, extending the visible area in the running direction.
- Expose dead‑zone size, smoothing factor, and look‑ahead distance as tunable parameters.
Constraints: Do not alter existing player movement or other camera logic beyond the smoothing changes.
Done when: The camera smoothly follows the player with no sudden jumps, and when running right the view shows a clear preview of the area ahead.
```

**Terms flash:** + smoothing

**Timings:** engine 0.48 ms, first token 529 ms, total 585 ms. tokens in 1928 / out 272 (cached in 1792)

## 7. coding: login loop

**Said** (app: terminal, mode: sharpen):

> the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure

**Picked:** domains `coding`, target `coding-agent`

**Translated prompt** (643 chars):

```text
Fix the login redirect loop: after a successful sign‑in the app sends the user back to the login page instead of the dashboard.  

Context: next, typescript  
Requirements:
- Diagnose the auth flow to determine why the session cookie is not persisting (e.g., cookie not set, SameSite/Secure attributes, token expiry, middleware redirect logic)
- Ensure the sign‑in handler correctly sets and reads the session cookie and redirects to the dashboard on success
Constraints: Do not alter existing UI or unrelated authentication features  
Done when: after signing in, the user is redirected to the dashboard and remains signed in on page refresh.
```

**Terms flash:** + auth flow, + handler

**Timings:** engine 0.13 ms, first token 352 ms, total 484 ms. tokens in 1888 / out 194 (cached in 896)

## 8. coding: slow dashboard + selection

**Said** (app: cursor, mode: sharpen):

> this is so slow when there's a lot of orders, make it faster

**Picked:** domains `coding`, target `coding-agent`

**Translated prompt** (720 chars):

```text
Speed up loading orders with their customers.

Context: Selected code fetches all orders then loops to fetch each customer individually (`await db.customer.findUnique`), causing N+1 queries.

Requirements:
- Replace the per‑order customer query with a single batch query (e.g., use Prisma `include` or `findMany` with `where: { id: { in: [...] } }`).
- Preserve the shape of the returned `orders` array with each order having a `customer` property.
- Do not modify any other parts of the codebase.

Constraints: Do not change the overall API or data contract.

Done when: The number of database queries is reduced to two (one for orders, one for customers) and loading time scales sub‑linearly with the number of orders.
```

**Terms flash:** + N+1 queries

**Timings:** engine 0.29 ms, first token 462 ms, total 486 ms. tokens in 1903 / out 221 (cached in 896)

## 9. coding: flaky test, literal mode

**Said** (app: iterm, mode: literal):

> uh the checkout test is flaky it like passes and then fails, no wait, it fails only on CI, figure out why

**Picked:** domains `coding`, target `coding-agent`

**Translated prompt** (83 chars):

```text
The checkout test is flaky; it passes locally but fails only on CI. Figure out why.
```

**Terms flash:** (none)

**Timings:** engine 0.43 ms, first token 380 ms, total 382 ms. tokens in 1886 / out 83 (cached in 1664)

## 10. image: cozy cafe wallpaper

**Said** (app: midjourney, mode: sharpen):

> a cozy coffee shop like at night, rainy outside, kinda moody, warm lights, for my desktop wallpaper

**Picked:** domains `general`, target `image`

**Translated prompt** (216 chars):

```text
cozy coffee shop interior at night, rain streaking the windows, moody atmosphere, warm lighting, wide-angle view, shallow depth of field, soft ambient glow, cinematic style, muted earth tones, tranquil mood --ar 16:9
```

**Terms flash:** (none)

**Timings:** engine 1.52 ms, first token 318 ms, total 404 ms. tokens in 1018 / out 130 (cached in 640)

## 11. image: product shot (chatgpt)

**Said** (app: chatgpt, mode: sharpen):

> make me a picture of my matcha can, like a clean product shot, on a pastel green background, kind of japanese minimal vibe, for instagram

**Picked:** domains `general`, target `chat`

**Translated prompt** (337 chars):

```text
Create a clean product shot of my matcha can on a pastel green background, styled with a Japanese minimal aesthetic, suitable for Instagram.

I’m working in Chrome on the ChatGPT website and need an image that looks like a polished product photo for social media.

Provide the generated image (high‑resolution JPEG/PNG) ready for upload.
```

**Terms flash:** (none)

**Timings:** engine 0.25 ms, first token 279 ms, total 300 ms. tokens in 968 / out 174 (cached in 512)

## 12. video: drone city shot

**Said** (app: flow, mode: sharpen):

> like a drone shot flying over tokyo at night, slow, neon everywhere, kinda blade runner, and then it goes down to a guy standing in the rain

**Picked:** domains `general`, target `video`

**Translated prompt** (267 chars):

```text
wide aerial shot, wide lens -> drone sweeps over neon‑lit Tokyo at night, then descends to reveal a man standing in the rain -> city skyline, rain‑slick streets -> slow dolly‑down -> night, rain‑lit neon lighting -> cinematic Blade Runner style -> ambient rain sound.
```

**Terms flash:** (none)

**Timings:** engine 0.16 ms, first token 419 ms, total 440 ms. tokens in 995 / out 199 (cached in 640)

## 13. music: lofi for studying

**Said** (app: suno, mode: sharpen):

> make a chill lofi beat for studying, kinda sad but cozy, rain sounds maybe, no vocals

**Picked:** domains `general`, target `music`

**Translated prompt** (142 chars):

```text
lo-fi hip hop, ambient -> modern -> 80 BPM -> analog synths, drum machine, vinyl crackle, rain sounds -> instrumental -> sad, cozy, low energy
```

**Terms flash:** (none)

**Timings:** engine 0.10 ms, first token 430 ms, total 430 ms. tokens in 961 / out 286 (cached in 640)

## 14. writing: cold email (Spanish speech)

**Said** (app: chatgpt, mode: sharpen):

> escríbeme un email corto para un inversor, que no suene desesperado, le conocí en una conferencia la semana pasada y quiero enseñarle mi demo

**Picked:** domains `general`, target `chat`

**Translated prompt** (317 chars):

```text
Write a concise, professional email to an investor you met at a conference last week, introducing your demo without sounding desperate. Mention the recent meeting, express interest in sharing the demo, and keep the tone courteous and confident. Provide the email body in plain text, a short paragraph (3‑4 sentences).
```

**Terms flash:** (none)

**Timings:** engine 1.23 ms, first token 335 ms, total 416 ms. tokens in 972 / out 163 (cached in 640)

## 15. writing: dictated note to a person

**Said** (app: slack, mode: sharpen):

> hey um tell Sam that the demo is moved to Thursday at 3, and he should bring the new build, thanks

**Picked:** domains `general`, target `chat`

**Translated prompt** (234 chars):

```text
Send Sam a Slack message stating that the demo has been moved to Thursday at 3 pm and that he should bring the new build.

The request is for a brief, informal notification to a colleague via Slack. No additional formatting is needed.
```

**Terms flash:** (none)

**Timings:** engine 0.18 ms, first token 377 ms, total 393 ms. tokens in 952 / out 155 (cached in 896)
