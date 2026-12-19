# slop eval: cases.jsonl

15 cases, 0 failed. Model `gpt-oss-120b` at `api.cerebras.ai`, reasoning low, streaming. Run 2026-12-19 (UTC).

Median first token **405 ms**, median total **436 ms**, median engine 0.49 ms. Timings are wall clock from this machine, one connection reused across cases (case 1 includes the TLS handshake).

| # | note | app | domains | target | first token ms | total ms |
|---|---|---|---|---|---|---|
| 1 | web: cheap-looking hero | cursor | web-design | coding-agent | 524 | 585 |
| 2 | web: janky scroll animation | claude | web-design | coding-agent | 282 | 361 |
| 3 | web: breaks on phone | vscode | web-design | coding-agent | 372 | 465 |
| 4 | game: floaty jump | cursor | game-dev | coding-agent | 335 | 404 |
| 5 | game: weak combat feel | ghostty | game-dev | coding-agent | 445 | 448 |
| 6 | game: camera, expand mode | zed | game-dev | coding-agent | 464 | 528 |
| 7 | coding: login loop | terminal | coding | coding-agent | 269 | 346 |
| 8 | coding: slow dashboard + selection | cursor | coding | coding-agent | 394 | 580 |
| 9 | coding: flaky test, literal mode | iterm | coding | coding-agent | 435 | 435 |
| 10 | image: cozy cafe wallpaper | midjourney | general | image | 323 | 374 |
| 11 | image: product shot (chatgpt) | chatgpt | general | chat | 308 | 335 |
| 12 | video: drone city shot | flow | general | video | 596 | 613 |
| 13 | music: lofi for studying | suno | general | music | 436 | 436 |
| 14 | writing: cold email (Spanish speech) | chatgpt | general | chat | 405 | 447 |
| 15 | writing: dictated note to a person | slack | general | chat | 421 | 434 |

## 1. web: cheap-looking hero

**Said** (app: cursor, mode: sharpen):

> ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place

**Picked:** domains `web-design`, target `coding-agent`

**Translated prompt** (765 chars):

```text
Refine the hero section to feel more premium, similar to Linear’s aesthetic, and align the buttons consistently.

Context: next, tailwind
Requirements:
- Increase whitespace around headline and supporting text; apply a refined type scale with larger display heading and tighter letter‑spacing.
- Use a restrained palette (single accent color) and subtle shadows; adhere to an 8px spacing grid.
- Ensure button hierarchy (primary, secondary) with consistent height, border radius, and spacing; align buttons horizontally and maintain proper alignment on mobile.
Constraints: keep existing copy and layout structure unchanged.
Done when: the hero presents a premium look with clear hierarchy and the buttons are consistently aligned on both desktop and mobile widths.
```

**Terms flash:** + refined type scale, + restrained palette, + button hierarchy, + subtle shadows

**Timings:** engine 2.11 ms, first token 524 ms, total 585 ms. tokens in 2041 / out 243 (cached in 0)

## 2. web: janky scroll animation

**Said** (app: claude, mode: sharpen):

> the cards when you scroll they like jump in weird and it feels janky, can you make it smoother, um, not too much though

**Picked:** domains `web-design`, target `coding-agent`

**Translated prompt** (479 chars):

```text
Smooth the card entrance animation on scroll

Context: react, framer-motion
Requirements:
- Animate only opacity and translateY (e.g., from 12‑16px to 0)
- Duration 250‑350 ms, easing ease‑out
- Add a brief stagger between cards
- Respect prefers‑reduced‑motion and remove any layout‑shifting effects
Constraints: keep animation subtle; do not add excessive motion
Done when: scrolling reveals cards with a smooth, jitter‑free fade‑and‑slide animation on both desktop and mobile.
```

**Terms flash:** (none)

**Timings:** engine 0.45 ms, first token 282 ms, total 361 ms. tokens in 2036 / out 206 (cached in 896)

## 3. web: breaks on phone

**Said** (app: vscode, mode: sharpen):

> on my phone the pricing page is totally broken, like the table goes off the screen and the text is tiny, fix that but don't touch desktop

**Picked:** domains `web-design`, target `coding-agent`

**Translated prompt** (871 chars):

```text
Fix the mobile layout of the pricing page so the table stays fully within the viewport and the text is at least 16 px, without altering the desktop view.

Context: pricing page; on phone the table overflows and text is tiny.
Requirements:
- Make the table responsive (e.g., fluid widths, wrap or stack columns) to prevent horizontal overflow at typical mobile breakpoints.
- Increase text size to a minimum of 16 px (use `clamp` or responsive units) for readability on small screens.
- Ensure touch targets remain at least 44 px high.
Constraints: do not modify any desktop styles or layout.
Done when: on a mobile viewport (≈375 px width) the table fits without scrolling horizontally and all text meets the 16 px minimum, while the desktop version appears unchanged.
Assumption: the project uses CSS (or a utility framework) where responsive media queries can be added.
```

**Terms flash:** (none)

**Timings:** engine 0.33 ms, first token 372 ms, total 465 ms. tokens in 2031 / out 367 (cached in 1920)

## 4. game: floaty jump

**Said** (app: cursor, mode: sharpen):

> um so the jump feels super floaty, like he just hangs up there forever, and the landing is kind of meh, fix it

**Picked:** domains `game-dev`, target `coding-agent`

**Translated prompt** (581 chars):

```text
Make the player's jump feel tighter and improve the landing feedback.

Context: Unity C#, PlayerController.cs

Requirements:
- Increase fall gravity multiplier to accelerate descent.
- Implement variable jump height (cut jump early on button release).
- Reduce apex hang time.
- Add a brief landing squash/stretch or impact animation to make landing feel responsive.

Constraints: Keep existing movement logic unchanged.

Done when a tap results in a short hop, a hold results in a full jump that falls faster than it rises, and landing includes a noticeable squash/stretch effect.
```

**Terms flash:** + variable jump height, + apex hang time

**Timings:** engine 0.19 ms, first token 335 ms, total 404 ms. tokens in 2012 / out 245 (cached in 896)

## 5. game: weak combat feel

**Said** (app: ghostty, mode: sharpen):

> when I hit the enemies it doesn't feel like anything, there's no oomph, and sometimes I die and I'm like, that wasn't fair, I wasn't even touching him

**Picked:** domains `game-dev`, target `coding-agent`

**Translated prompt** (795 chars):

```text
Add impact feedback to player hits and fix unfair damage detection.

Context: Godot project
Requirements:
- Implement a brief hit stop (freeze frame) followed by a short screen shake and a visual hit flash on enemies when the player deals damage.
- Apply a small knockback force to enemies on hit.
- Adjust the player’s hurtbox/collision shape to match the visible sprite so damage only registers when sprites overlap.
- Expose hit‑stop duration, shake intensity, flash color, and knockback strength as editable parameters.
Constraints: preserve existing damage calculation logic.
Done when: hitting an enemy triggers visible feedback and the player only loses health when the collision shapes intersect the sprite area. 
Assumption: the project uses Godot’s built‑in physics and node hierarchy.
```

**Terms flash:** + screen shake, + hit flash, + hit stop, + knockback

**Timings:** engine 0.80 ms, first token 445 ms, total 448 ms. tokens in 2008 / out 373 (cached in 1920)

## 6. game: camera, expand mode

**Said** (app: zed, mode: expand):

> the camera is super annoying, it kinda lags behind and then snaps, and when you run right you can't see what's coming

**Picked:** domains `game-dev`, target `coding-agent`

**Translated prompt** (721 chars):

```text
Improve the camera’s responsiveness.  
Context: standard player‑follow camera script in the project.  
Requirements:  
- Replace abrupt snap with continuous smoothing (adjust lerp/damping factor).  
- Reduce dead‑zone lag so the camera tracks player movement promptly.  
- Add forward look‑ahead offset when the player moves right so upcoming terrain is visible.  
Constraints: keep existing camera bounds and overall camera system unchanged.  
Done when: the camera follows the player smoothly without sudden jumps, and when running right the view includes forward space instead of lagging behind.  
Assumption: the camera is implemented via a typical Unity follow script that exposes smoothing and dead‑zone parameters.
```

**Terms flash:** + camera bounds, + smoothing

**Timings:** engine 0.43 ms, first token 464 ms, total 528 ms. tokens in 1992 / out 294 (cached in 1792)

## 7. coding: login loop

**Said** (app: terminal, mode: sharpen):

> the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure

**Picked:** domains `coding`, target `coding-agent`

**Translated prompt** (771 chars):

```text
Fix the login redirect loop: after a successful sign‑in the app redirects back to the login page instead of the dashboard. Investigate the authentication flow, focusing on session cookie handling (e.g., cookie set/read, SameSite/Secure attributes) to identify why the session is not retained.

Context: next, typescript
Requirements:
- Reproduce the issue: sign in, observe immediate redirect back to login.
- Examine middleware or route guards that check authentication state and the code that sets the session cookie.
- Ensure the cookie is correctly set on sign‑in and read on subsequent requests; adjust cookie options if needed.
Constraints: Do not alter unrelated pages or features.
Done when: signing in lands on the dashboard and a page refresh keeps the session.
```

**Terms flash:** (none)

**Timings:** engine 0.55 ms, first token 269 ms, total 346 ms. tokens in 1952 / out 216 (cached in 896)

## 8. coding: slow dashboard + selection

**Said** (app: cursor, mode: sharpen):

> this is so slow when there's a lot of orders, make it faster

**Picked:** domains `coding`, target `coding-agent`

**Translated prompt** (728 chars):

```text
Speed up order loading by eliminating the N+1 queries in the selected code.

Context: 
'''js
const orders = await db.order.findMany();
for (const o of orders) { 
  o.customer = await db.customer.findUnique({ where: { id: o.customerId } }); 
}
'''
Requirements:
- Replace the per‑order `findUnique` calls with a single query that fetches customers for all orders (e.g., use `include`, `join`, or a batch `findMany` with `where id IN (…)`).
- Preserve the existing shape of the `orders` array and each `order.customer` property.
Constraints: Do not alter any other logic or data returned by the function.
Done when: loading many orders shows a measurable reduction in execution time (e.g., at least 2× faster for a large dataset).
```

**Terms flash:** + N+1 queries

**Timings:** engine 0.55 ms, first token 394 ms, total 580 ms. tokens in 1967 / out 251 (cached in 1792)

## 9. coding: flaky test, literal mode

**Said** (app: iterm, mode: literal):

> uh the checkout test is flaky it like passes and then fails, no wait, it fails only on CI, figure out why

**Picked:** domains `coding`, target `coding-agent`

**Translated prompt** (78 chars):

```text
The checkout test is flaky; it passes locally but fails on CI. Figure out why.
```

**Terms flash:** (none)

**Timings:** engine 0.66 ms, first token 435 ms, total 435 ms. tokens in 1950 / out 66 (cached in 1792)

## 10. image: cozy cafe wallpaper

**Said** (app: midjourney, mode: sharpen):

> a cozy coffee shop like at night, rainy outside, kinda moody, warm lights, for my desktop wallpaper

**Picked:** domains `general`, target `image`

**Translated prompt** (220 chars):

```text
cozy coffee shop interior at night, rain pouring outside, warm lighting, moody atmosphere, wide shot, 35mm lens, moderate depth of field, soft warm light, photo‑realistic, warm muted palette, contemplative mood --ar 16:9
```

**Terms flash:** (none)

**Timings:** engine 0.49 ms, first token 323 ms, total 374 ms. tokens in 1090 / out 176 (cached in 640)

## 11. image: product shot (chatgpt)

**Said** (app: chatgpt, mode: sharpen):

> make me a picture of my matcha can, like a clean product shot, on a pastel green background, kind of japanese minimal vibe, for instagram

**Picked:** domains `general`, target `chat`

**Translated prompt** (222 chars):

```text
Create a clean product shot of my matcha can on a pastel‑green background with a Japanese minimal aesthetic, sized for Instagram.

I need the image ready for posting on Instagram, so it should be square and visually crisp.
```

**Terms flash:** (none)

**Timings:** engine 0.46 ms, first token 308 ms, total 335 ms. tokens in 1032 / out 124 (cached in 896)

## 12. video: drone city shot

**Said** (app: flow, mode: sharpen):

> like a drone shot flying over tokyo at night, slow, neon everywhere, kinda blade runner, and then it goes down to a guy standing in the rain

**Picked:** domains `general`, target `video`

**Translated prompt** (279 chars):

```text
Aerial drone shot with wide-angle lens, soaring over neon‑lit Tokyo skyscrapers at night, slowly dolly‑in as the city glows like Blade Runner, then descending to reveal a lone man standing in the rain; night lighting with rain‑slick streets, cinematic style, ambient rain sounds.
```

**Terms flash:** (none)

**Timings:** engine 0.48 ms, first token 596 ms, total 613 ms. tokens in 1074 / out 214 (cached in 1024)

## 13. music: lofi for studying

**Said** (app: suno, mode: sharpen):

> make a chill lofi beat for studying, kinda sad but cozy, rain sounds maybe, no vocals

**Picked:** domains `general`, target `music`

**Translated prompt** (94 chars):

```text
lo-fi hip hop, 80 BPM, rain sounds, dusty drums, vinyl crackle, instrumental, melancholic cozy
```

**Terms flash:** (none)

**Timings:** engine 0.42 ms, first token 436 ms, total 436 ms. tokens in 1093 / out 149 (cached in 1024)

## 14. writing: cold email (Spanish speech)

**Said** (app: chatgpt, mode: sharpen):

> escríbeme un email corto para un inversor, que no suene desesperado, le conocí en una conferencia la semana pasada y quiero enseñarle mi demo

**Picked:** domains `general`, target `chat`

**Translated prompt** (292 chars):

```text
Write a short email in Spanish to an investor I met at a conference last week, inviting them to see my demo, with a confident tone that doesn’t sound desperate. Include a brief reminder of where we met and a concise call‑to‑action for scheduling a demo. No fluff, professional but personable.
```

**Terms flash:** (none)

**Timings:** engine 0.54 ms, first token 405 ms, total 447 ms. tokens in 1036 / out 159 (cached in 1024)

## 15. writing: dictated note to a person

**Said** (app: slack, mode: sharpen):

> hey um tell Sam that the demo is moved to Thursday at 3, and he should bring the new build, thanks

**Picked:** domains `general`, target `chat`

**Translated prompt** (84 chars):

```text
Hey Sam, the demo is moved to Thursday at 3, and please bring the new build. Thanks.
```

**Terms flash:** (none)

**Timings:** engine 1.55 ms, first token 421 ms, total 434 ms. tokens in 1016 / out 75 (cached in 896)
