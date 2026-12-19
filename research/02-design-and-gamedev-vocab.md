# 02 - Vocabulary maps: web/UI/motion design and game development

Input for `packs/web-design.md` and `packs/game-dev.md`. Written 2026-12-20.

**Evidence tags.** `[V]` = checked this session against the URL given. `[M]` = established practice or library behavior, not re-checked this session. `[?]` = recent, contested or version-dependent: re-check before it goes into a shipped pack.

**How to use this file.** Each row is `what the user says -> precise terms -> what to tell the agent`. The "tell the agent" cell is the part that gets pasted into the expert prompt: it holds concrete numbers, property names and library calls, because agents act on those and ignore adjectives. Do not load a whole dictionary into the system prompt (latency and noise): route by trigger words, inject the 8-15 best-matching rows. Part C at the end has pack-authoring notes.

## Sources checked this session
- View Transitions (MDN) https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API [V]; Chrome 2025 update https://developer.chrome.com/blog/view-transitions-in-2025 [V]; same-document Baseline (Firefox 144, 2025-10-14) https://web.dev/blog/same-document-view-transitions-are-now-baseline-newly-available [V]
- Scroll-driven animations (MDN) https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_scroll-driven_animations [V]
- Material 3 motion tokens, read from source https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-sys-motion.scss [V]; spec page https://m3.material.io/styles/motion/easing-and-duration/tokens-specs (JS-rendered, no text extracted)
- Apple HIG Motion https://developer.apple.com/design/human-interface-guidelines/motion [V, via Apple's JSON]
- Motion (ex Framer Motion) transitions https://motion.dev/docs/react-transitions [V]; layout animations https://motion.dev/docs/react-layout-animations ; reduced motion https://motion.dev/docs/react-use-reduced-motion
- GSAP Flip https://gsap.com/docs/v3/Plugins/Flip/ [V]; ScrollTrigger https://gsap.com/docs/v3/Plugins/ScrollTrigger/ ; GSAP became 100% free incl. plugins (3.13, license from 2025-04-30) https://webflow.com/blog/gsap-becomes-free [V]
- Lenis https://github.com/darkroomengineering/lenis [V]
- Anthropic, "Prompting for frontend aesthetics" https://platform.claude.com/cookbook/coding-prompting-for-frontend-aesthetics [V via search snippets]
- Vercel Web Interface Guidelines https://vercel.com/design/guidelines ; Emil Kowalski https://emilkowal.ski/ui/you-dont-need-animations ; Josh Comeau, springs in CSS `linear()` https://www.joshwcomeau.com/animation/linear-timing-function/ ; MDN `linear()` https://developer.mozilla.org/en-US/docs/Web/CSS/easing-function/linear ; `prefers-reduced-motion` https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion ; `@starting-style` https://developer.mozilla.org/en-US/docs/Web/CSS/@starting-style (URLs resolve, titles checked)
- shadcn/ui https://ui.shadcn.com/docs ; Radix https://www.radix-ui.com/primitives ; R3F https://r3f.docs.pmnd.rs/getting-started/introduction ; Tailwind https://tailwindcss.com/docs/animation
- Awwwards animation collection https://www.awwwards.com/awwwards/collections/animation/ ; Codrops (Cloudflare-blocked from CLI, not read) https://tympanus.net/codrops/
- Games: Celeste source (official, Maddy Thorson / Extremely OK Games) https://github.com/NoelFB/Celeste [V, `Player.cs` constants read]; "Juice it or lose it" (Jonasson and Purho) https://www.youtube.com/watch?v=Fy0aCDmgnxg [V title]; "The art of screenshake" (Nijman, Vlambeer) https://www.youtube.com/watch?v=AJdEqssNZ-U [V title]; "Why Does Celeste Feel So Good to Play?" (GMTK) https://www.youtube.com/watch?v=yorTG9at90g [V title]; "Secrets of Game Feel and Juice" (GMTK) https://www.youtube.com/watch?v=216_5nu4aVQ [V title]; "Math for Game Programmers: Building a Better Jump" (Pittman, GDC 2016) https://www.youtube.com/watch?v=hG9SzQxaCm8 [V title]; Swink, "Game Feel: The Secret Ingredient" https://www.gamedeveloper.com/design/game-feel-the-secret-ingredient [V title]; Swink's book *Game Feel* (2008) [M]
- Engines: Cinemachine Position Composer (dead zone, soft zone, look-ahead, damping) https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/CinemachinePositionComposer.html [V]; Cinemachine Impulse https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/CinemachineImpulse.html [V]; Unity ObjectPool https://docs.unity3d.com/ScriptReference/Pool.ObjectPool_1.html [V]; Godot CharacterBody2D https://docs.godotengine.org/en/stable/classes/class_characterbody2d.html [V], Camera2D https://docs.godotengine.org/en/stable/classes/class_camera2d.html [V], Tween https://docs.godotengine.org/en/stable/classes/class_tween.html [V], NavigationAgent2D https://docs.godotengine.org/en/stable/classes/class_navigationagent2d.html [V], MultiMesh https://docs.godotengine.org/en/stable/tutorials/performance/using_multimesh.html [V]; Unreal GAS https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-ability-system-for-unreal-engine [V], Behavior Trees https://dev.epicgames.com/documentation/en-us/unreal-engine/behavior-trees-in-unreal-engine [V], Enhanced Input https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine [V], Nanite https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine [V]
- AI/net: Orkin, GOAP in F.E.A.R. https://www.gamedevs.org/uploads/three-states-plan-ai-of-fear.pdf [V resolves]; Dave Mark, utility theory https://www.gdcvault.com/play/1012410/Improving-AI-Decision-Modeling-Through [V title]; Reynolds steering https://www.red3d.com/cwr/steer/ [V resolves]; Red Blob A* https://www.redblobgames.com/pathfinding/a-star/introduction.html [V]; Gaffer "Fix your timestep" https://gafferongames.com/post/fix_your_timestep/ [V resolves]; Gambetta client prediction https://www.gabrielgambetta.com/client-side-prediction-server-reconciliation.html [V resolves]; GGPO https://github.com/pond3r/ggpo [V]; Infil, netcode https://words.infil.net/w02-netcode.html [V]; Overwatch Gameplay Architecture and Netcode https://www.youtube.com/watch?v=W3aieHjyNvw [V title]; Berlin Interpretation http://www.roguebasin.com/index.php/Berlin_Interpretation [V]
- Engine docs seen live: Unity manual is at 6000.7 (Unity 6.7), Unreal docs at 5.9, Cinemachine 3.1.x, Godot stable = 4.x. Versions drift fast, which is why the skeleton in B4 demands the version.

---

# PART A. Web / UI / motion design

## A0. Translator rules for this domain
1. Vibe words are under-determined ("modern", "premium"). Resolve each into 4 axes: **type, color, spacing/density, motion**. Name one reference (Linear, Stripe, Apple, Vercel, an editorial magazine) so the agent has a concrete target.
2. Animation requests need five facts or the agent guesses: **trigger** (hover, click, scroll, route change), **what moves** (property), **duration and easing/spring**, **library or native API**, **reduced-motion fallback**.
3. Agents default to the statistical average UI (see A3). Always add a small ban list and one "memorable idea".
4. Keep the user's scope. "Make the button feel nice" does not become a redesign. Put added assumptions in one trailing line ("Assumed: Tailwind + Motion already installed; say if not").
5. Browser-support caveats belong in the prompt when the technique is new (view transitions cross-document, scroll-driven animations, `interpolate-size`): ask for a progressive-enhancement fallback.

## A1. Vibe dictionary (web, UI, motion): 98 entries

### Looks and reference styles
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 1 | "premium", "expensive" | restraint, whitespace, hairline borders, type contrast, slow eased motion | One accent color on a neutral ramp. Section padding 96-160px, max 1-2 type families, display type 56-96px with letter-spacing -0.02 to -0.04em, 1px borders at 6-10% opacity, layered soft shadows, real photography or product renders, no emoji, no stock gradients. Motion 400-700ms, emphasized-decelerate easing `cubic-bezier(0.05,0.7,0.1,1)`. Fewer elements per screen. [M] |
| 2 | "clean" | alignment, consistent spacing scale, low element count | 4/8pt spacing scale, one alignment axis, content max-width 1200px (text 60-75ch), neutral palette + one accent, one radius value family, remove borders where spacing already groups. [M] |
| 3 | "minimal" | reduction, not decoration | One typeface, one accent, no shadows or gradients, hairline dividers only, every element must carry information or an action. |
| 4 | "modern" | under-specified: pick an idiom | Ask or assume one: Linear/Vercel (dark, mono, hairlines), Stripe (mesh gradients, layered shadows), bento grid, editorial. Use variable fonts, `oklch()` palette, radius 12-24px, container queries. |
| 5 | "techy", "futuristic", "hacker" | dark mode, monospace labels, grid/dot background, glow accent | Near-black base (`#0a0a0a`-`#0b0d10`), mono for labels/numbers (Geist Mono, JetBrains Mono), 1px borders, dot-grid or line-grid background at 4-8% opacity, one neon accent (cyan/lime) used only for state and CTAs, data-dense panels, terminal motifs. Avoid default neon-on-black everywhere. |
| 6 | "playful", "fun", "cute" | rounded geometry, saturated multi-hue palette, springy motion, tactile elements | Radius 20-32px, 3-4 saturated hues, rounded/quirky display font (e.g. Bricolage Grotesque, Fredoka), cards rotated +/-1-2 deg, stickers, chunky 2px borders with hard offset shadows, hover = squash/stretch, springs with `bounce` 0.3-0.5. |
| 7 | "brutalist", "neo-brutalist" | raw grid, hard borders, hard offset shadows, flat color | 2-4px solid black borders, shadows `4px 4px 0 #000` with zero blur, flat saturated blocks (yellow, pink, blue) on off-white, heavy grotesk or mono type, visible grid, no gradients, intentionally unpolished. Pure "web brutalism" = raw HTML, system serif, default links. |
| 8 | "Apple-like" | oversized type, whitespace, scroll-pinned product storytelling, translucent blur nav | Hero type 80-120px weight 600, huge margins, full-bleed product imagery, sticky sections with scroll-scrubbed media (GSAP ScrollTrigger `pin` + `scrub`, or canvas image sequence), nav `backdrop-filter: saturate(180%) blur(20px)`, pill buttons, spring-like easing, restrained palette. "Liquid glass" (iOS 26 look) has no faithful CSS equivalent; approximate with blur + specular border `[?]`. |
| 9 | "Linear-like" | dark, hairlines, subtle glows, dense UI, keyboard-first | Near-black surfaces, 1px borders `rgba(255,255,255,0.06-0.1)`, radial glow behind hero, gradient text on headline only, Inter Display-style tight tracking, 13-14px UI text, spotlight cards (mouse-following radial gradient via CSS vars `--x/--y`), motion 150-250ms. [M] |
| 10 | "Stripe-like" | mesh/animated gradients, layered shadows, precision | Soft multi-stop mesh gradient hero (same hue family, shifted in oklch), 2-3 layered shadows, tabular numerals, gradient-border cards, real code/UI snippets as visuals, calm blues and violets (carefully: see slop list). [M] |
| 11 | "Vercel/Geist-like" | monochrome, hairline, mono accents | Black/white/gray ramp, Geist Sans + Geist Mono, 1px borders, dot grid, tiny uppercase labels, near-zero decoration. Vercel's rulebook is a good checklist: https://vercel.com/design/guidelines |
| 12 | "editorial", "magazine" | serif display, typographic hierarchy, asymmetric grid | Display serif (Fraunces, Instrument Serif, Playfair), sans or serif text at 18-20px/1.6, drop caps, pull quotes, thin rules, captions, small-caps eyebrow labels, 12-col asymmetric layout, art-directed large imagery, measure 65-75ch. |
| 13 | "luxury", "elegant" | high-contrast serif, wide-tracked caps, muted metallics, negative space | Bodoni Moda or Cormorant display, caps labels +0.15em tracking, black/cream/muted gold, 1px lines, slow fades 600-900ms, cinematic imagery. |
| 14 | "bold", "loud", "punchy" | oversized type, saturated blocks, heavy weights | `font-size: clamp(3rem, 10vw, 10rem)`, weight 800-900, line-height 0.9-1.0, high-contrast color blocks, marquee strip. |
| 15 | "friendly", "approachable", "warm" | rounded sans, warm neutrals, illustration, soft shadow | Warm off-white (`#faf7f2`), terracotta/amber accent, rounded sans, radius 12-16px, soft shadows, human copy and illustration. |
| 16 | "trustworthy", "corporate", "enterprise" | conventional hierarchy, social proof, calm motion | Blue/neutral palette, 12-col grid, clear H1/H2/body ladder, logos + metrics + security badges, minimal motion, IBM Plex or Inter. |
| 17 | "retro", "Y2K", "vaporwave", "pixel" | era-specific tropes | Chrome gradients, bevels, pixel fonts (Press Start 2P, VT323), CRT scanlines, VHS noise, 90s grid horizon. Name the exact era. |
| 18 | "glassy", "frosted", "glassmorphism" | backdrop blur, translucent layers, specular border | `backdrop-filter: blur(16-24px) saturate(150%)`, `background: rgba(255,255,255,0.08-0.2)`, 1px inner border `rgba(255,255,255,0.2)`, over a colorful background only. Check contrast: glass often fails 4.5:1. |
| 19 | "bento", "card layout like Apple's features page" | bento grid | CSS grid with mixed row/col spans, uniform 12-16px gap, radius 20-28px, one idea per cell, one hero cell. |
| 20 | "cinematic", "immersive" | full-bleed video/WebGL, letterbox, grain, vignette, scroll-scrubbed camera | Full-bleed hero video or R3F scene, dark vignette, film grain overlay 3-6%, slow easing, scroll-scrubbed camera moves (ScrollTrigger `scrub` or drei `ScrollControls`), poster fallback. |
| 21 | "dark mode" | elevation by lightness, desaturated accents, off-white text | Base `#0a0a0a`-`#121212` (not pure black), raise surfaces with lighter fills not shadows, text `#e5e5e5`, desaturate accents ~10-20%, tokens + `prefers-color-scheme` + CSS `light-dark()`. |

### Typography
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 22 | "font looks generic/default" | display + text pairing; avoid overused defaults | Anthropic's guidance flags Inter, Roboto, Arial, system fonts and also notes models converge on Space Grotesk. Pick a distinctive display face plus a refined text face (e.g. Instrument Serif + Geist; Fraunces + Inter Tight; General Sans), variable fonts, self-hosted, `font-display: swap`. [V] |
| 23 | "text too small / hard to read" | body size, line-height, measure, contrast | Body 16-18px minimum, line-height 1.5-1.7, measure 60-75ch, contrast >= 4.5:1 (3:1 large text), fluid sizes with `clamp()`. |
| 24 | "headline needs punch" | type scale, tracking, leading, balance | Scale ratio 1.25-1.333, display `clamp()`, weight 600-800, letter-spacing -0.02 to -0.04em, line-height 1.0-1.1, `text-wrap: balance`. |
| 25 | "hierarchy is flat" | 3 levels, size/weight/color contrast | Max 3 emphasis levels per view; eyebrow label (12px uppercase +0.08em), H1/H2/body at distinct sizes; secondary text in muted color, not smaller than 14px. |
| 26 | "animated text", "kinetic typography" | split text, masked line reveal, stagger | Split into chars/words/lines (GSAP SplitText, free since 3.13), wrap lines in `overflow:hidden`, animate `yPercent 100 -> 0`, stagger 0.03-0.06s, trigger on view; alternatives: Motion variants, CSS `@keyframes`. Reduced-motion: show text immediately. |
| 27 | "numbers jump around / counter" | tabular figures, count-up | `font-variant-numeric: tabular-nums`; count-up on view over 0.8-1.5s with ease-out; rolling digits ("odometer") via Motion or NumberFlow `[?]`. |
| 28 | "gradient text" | `background-clip: text` | 2-3 stops within one hue family, headline only, never body. |
| 29 | "mono/techy labels" | mono for metadata | Geist Mono / JetBrains Mono at 11-13px, uppercase, +0.04em, for tags, timestamps, numbers. |

### Color
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 30 | "colors feel off/harsh" | tokenized palette, 60-30-10, oklch ramps | Define a neutral ramp (50-950) + one brand ramp in `oklch()`, semantic tokens (`background`, `foreground`, `muted`, `accent`, `destructive`, as shadcn does), 60/30/10 rule, verify WCAG contrast. |
| 31 | "make it pop" | contrast and a single accent | Saturated accent only on the primary CTA and active state; everything else neutral; raise contrast, not saturation everywhere. |
| 32 | "soft", "pastel", "muted", "earthy" | low chroma, analogous hues | oklch chroma 0.02-0.08, hues within ~40 deg, warm neutrals. |
| 33 | "gradient that doesn't look cheap" | same-hue gradients, noise, mesh | Shift hue <= 30 deg in oklch, add 3-6% noise overlay, avoid purple-to-pink-to-blue default, use mesh gradients or a single radial glow. |
| 34 | "glow", "neon" | colored blur shadow, blurred blobs | `box-shadow: 0 0 40px color-mix(in oklch, var(--accent) 30%, transparent)`; blurred radial blobs behind content (`filter: blur(120px)`) at <= 30% opacity; use sparingly. |
| 35 | "match my brand/logo colors" | design tokens from brand | Extract 1-2 brand colors, derive ramps, expose as CSS variables / Tailwind v4 `@theme`, don't hardcode hex across components. |

### Spacing, layout, responsiveness
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 36 | "spacing feels off/cramped" | spacing scale, proximity | 4/8pt scale (Tailwind steps), section padding 96-128px desktop / 64px mobile, inner gaps smaller than outer gaps (proximity), align to grid. |
| 37 | "feels cluttered" | progressive disclosure, one primary action | One primary action per view, replace borders with spacing, collapse secondary actions into menus, cut copy by half, increase whitespace. |
| 38 | "looks bad on phone" | mobile-first, fluid, touch targets | Mobile-first, breakpoints 640/768/1024/1280, container queries, `clamp()` type, touch targets >= 44x44px, `dvh` not `vh`, safe-area insets, no hover-only affordances. |
| 39 | "boring layout / everything centered" | asymmetry, grid-breaking, split layouts | 12-col grid, offset/overlap one element, sticky side column, split hero (text left, product right), vary section rhythm. |
| 40 | "hero is weak" | value prop, CTA hierarchy, product-in-context | One H1 stating the outcome, subhead <= 20 words, one primary + one secondary CTA, product visual in real context (not abstract blobs), proof strip right below. |
| 41 | "sticky/smart header" | sticky, hide-on-scroll, active indicator | `position: sticky`, blur background, hide on scroll down / show on scroll up, active-link pill animated with shared layout (`layoutId`). |
| 42 | "card grid" | auto-fit grid | `grid-template-columns: repeat(auto-fit, minmax(280px, 1fr))`, equal heights, `aspect-ratio` on media. |
| 43 | "rounded corners" | radius scale, nested radius | Scale 4/8/12/16/24; nested radius = outer radius - padding; consistent across components. |

### Depth, surface, texture
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 44 | "needs depth", "3D feel", "layered" | elevation scale, layered shadows, top highlight | 2-3 stacked shadows (e.g. `0 1px 2px rgba(0,0,0,.04), 0 8px 24px rgba(0,0,0,.08)`), 1px top inner highlight, tint shadows to the surface hue, consistent z-layers. |
| 45 | "soft shadows" | low-opacity, large-blur, tinted | Opacity 4-10%, blur 16-40px, y-offset 4-12px, never pure black at high opacity. |
| 46 | "not flat", "texture", "grain" | noise overlay, paper texture | SVG `feTurbulence` or PNG noise at 3-8% opacity with `mix-blend-mode: overlay`, fixed pseudo-element, `pointer-events: none`. |
| 47 | "neumorphism / soft UI" | dual light/dark shadows | Works for low-contrast tactile controls only; fails accessibility for most uses; usually steer to subtle elevation instead. |
| 48 | "tilt card / 3D hover" | perspective, pointer-driven rotateX/Y | `perspective: 1000px`, rotate max 8-12 deg from pointer position, glare gradient following cursor, spring smoothing; disable on touch. |

### Imagery, icons, media
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 49 | "better images" | art direction, consistent ratio, device frames | No generic stock. Use real product screenshots in device frames or consistent generated imagery with a stated style; `object-fit: cover`, fixed aspect ratios, AVIF/WebP with `srcset`, blur-up placeholders. |
| 50 | "icons look childish/inconsistent" | single icon set, consistent stroke | One set (Lucide, Phosphor, Radix Icons, Heroicons), 1.5px stroke, 20/24px grid, never emoji as icons. |
| 51 | "3D product / interactive 3D" | Three.js / React Three Fiber, drei, GLB | R3F + drei (`OrbitControls`, `Environment`, `ContactShadows`), compressed GLB (Draco/meshopt), lazy-loaded Canvas with poster fallback, `frameloop="demand"` when static, cap DPR at 2. https://r3f.docs.pmnd.rs/getting-started/introduction |
| 52 | "video background" | muted autoplay loop | `muted autoplay loop playsInline` + `poster`, <= 2-4MB WebM/MP4, pause when offscreen (IntersectionObserver), reduced-motion shows the poster. |
| 53 | "animated icons/illustration" | Lottie vs Rive vs SVG | Lottie/dotLottie for one-shot decorative; Rive for interactive state machines; Spline for 3D embeds; CSS/SVG for simple (stroke-dashoffset). |

### Motion: foundations and vocabulary
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 54 | "make it animated", "feels static" | purpose, trigger, property, duration | State trigger, what moves, duration, easing. Animate `transform` and `opacity` only. Durations by size: micro 100-200ms, standard 200-300ms, large 300-500ms. Apple HIG: purposeful, optional, brief and precise for feedback [V]. |
| 55 | "smooth" | compositor properties, easing, 60fps | Use `transform`/`opacity`, ease-out or spring (never linear for UI), no layout-property animation (`width`, `height`, `top`, `left`), `will-change` only during animation. |
| 56 | "snappy", "responsive" | short duration, strong ease-out, stiff spring | 120-200ms, `cubic-bezier(0.2,0,0,1)` (M3 standard [V]), or spring `stiffness 500, damping 35`; no entry delay, no overshoot. |
| 57 | "bouncy", "springy" | spring physics, bounce/overshoot | Motion: `type:"spring", bounce:0.3-0.5, visualDuration:0.4-0.6` (docs list `bounce` default 0.25, range -1..1 [V]); or `stiffness 300 / damping 15-20`; overshoot <= ~10%. CSS only: approximate with `linear()` easing (Josh Comeau). |
| 58 | "natural", "organic", "physical" | springs, velocity continuity, follow-through | Springs (they keep velocity when interrupted: Motion `visualDuration` accounts for it [V]), ease-out for entrances, ease-in for exits, stagger and overlap for follow-through; asymmetric in/out. |
| 59 | "easing" (the user is confused) | cubic-bezier families | ease-out = arrivals; ease-in = departures; ease-in-out = on-screen moves; `linear` only for progress, marquees, shimmer. Named curves: easeOutExpo-like `cubic-bezier(0.16,1,0.3,1)` (editorial/luxe), back-out overshoot `cubic-bezier(0.34,1.56,0.64,1)` (playful). |
| 60 | "standard motion timings" (Material) | M3 tokens | Durations short1..4 = 50/100/150/200ms, medium1..4 = 250/300/350/400, long1..4 = 450/500/550/600, extra-long1..4 = 700/800/900/1000 [V]. Easing: standard `(0.2,0,0,1)`, emphasized-decelerate `(0.05,0.7,0.1,1)`, emphasized-accelerate `(0.3,0,0.8,0.15)`, legacy `(0.4,0,0.2,1)` [V values; name mapping per M3 spec, M]. Rule: enter with decelerate, exit with accelerate, exit shorter than enter. |

### Motion: transitions, morphing, shared elements
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 61 | "morph A into B", "this thing should turn into that" | shared-element transition, FLIP, SVG path morph | Choose by case. Layout/DOM change: View Transitions API (`document.startViewTransition()`, unique `view-transition-name` per element) [V], or Motion `layoutId`, or GSAP Flip (`Flip.getState` -> change DOM -> `Flip.from`, `scale:true`, `absolute:true`) [V]. Shape morph: GSAP MorphSVG (free) or flubber. Never animate `width/height` directly; use FLIP (First, Last, Invert, Play) [V]. |
| 62 | "click a card and it expands into the detail page/modal" | shared-element expand | Same-document: `view-transition-name: card-${id}` on card and detail hero, set inside the `startViewTransition` callback, name must be unique at capture time. Motion alt: matching `layoutId`. Dialog via Radix (focus trap, Esc, restore focus). Customize `::view-transition-group(*)` duration 350-450ms with emphasized easing. |
| 63 | "smooth page transitions" | route transition, cross-document view transitions | MPA: `@view-transition { navigation: auto; }` on both pages, hooks `pageswap`/`pagereveal` [V]. SPA: `startViewTransition` around the router update (Astro `ClientRouter`, Next/React: experimental `<ViewTransition>` `[?]`) or Motion `AnimatePresence mode="wait"`. Default crossfade is `::view-transition-old(root)`/`-new(root)`. Same-document is Baseline since Oct 2025 (Firefox 144) [V]; cross-document is Chromium + Safari, check Firefox `[?]`. Add a fallback: no animation. |
| 64 | "list reorders/animates when items change" | layout animation, FLIP, auto-animate | Motion `layout` prop + `AnimatePresence` (exit) or `Reorder.Group`; or `@formkit/auto-animate`; stable `key`s; dnd-kit for drag. |
| 65 | "tabs/active pill slides to the selected item" | shared layout indicator | One indicator element with `layoutId="active-pill"` rendered inside the active tab; spring `stiffness 500, damping 40`. |
| 66 | "dropdown/popover opens nicely" | origin-aware scale+fade, exit faster | Radix primitive; `transform-origin` from trigger (`--radix-popover-content-transform-origin`), scale 0.95 -> 1 + fade, 120-180ms, exit ~70% of enter. CSS-only entry with `@starting-style` + `transition-behavior: allow-discrete` (MDN page exists [V], exact usage [M]). |
| 67 | "accordion/collapse animates height" | animating to `auto` height | `interpolate-size: allow-keywords` (Chromium, `[?]` support) or grid trick `grid-template-rows: 0fr -> 1fr`, or Radix Accordion with `--radix-accordion-content-height`, or Motion `height:"auto"`. |
| 68 | "modal/drawer/bottom sheet feels native" | gesture-driven sheet | Vaul (drawer) or Motion drag with `dragConstraints`, velocity-based dismiss, rubber-band `dragElastic`, spring release, backdrop fade, body scroll lock. |
| 69 | "drag and swipe" | pointer events, velocity, elastic constraints | Motion `drag`, `dragSnapToOrigin`, `onDragEnd` with offset+velocity thresholds; `touch-action` set correctly. |

### Motion: stagger, scroll, parallax
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 70 | "animate in one after another", "cascade" | stagger | Child delay 40-80ms, cap total <= ~600ms; Motion `stagger(0.06)` via `delayChildren` (supports `from: "center"` and grid) [V]; GSAP `stagger`; CSS `animation-delay: calc(var(--i) * 60ms)`. |
| 71 | "fade up as I scroll", "reveal on scroll" | scroll-triggered reveal | `translateY(16-24px)` + opacity over 500-700ms ease-out, trigger when ~20-30% visible, once only: Motion `whileInView` + `viewport={{ once:true, amount:0.3 }}`, or IntersectionObserver, or CSS `animation-timeline: view()` with `animation-range: entry 0% cover 30%` [V]. Do not reveal everything; keep above-the-fold static. |
| 72 | "scroll-driven", "scrollytelling", "pinned sections" | pin, scrub, scroll-linked | GSAP ScrollTrigger `pin:true, scrub:0.5-1, start:"top top", end:"+=2000"` [V lib]; CSS-native: `animation-timeline: scroll()/view()` + `animation-range`, guarded by `@supports (animation-timeline: scroll())` [V]; Motion `useScroll` + `useTransform`. |
| 73 | "smooth/buttery scrolling" | inertial smooth scroll | Lenis (`lerp: 0.1`, `smoothWheel`, `autoRaf` or `lenis.raf` in `gsap.ticker`, `lenis.on('scroll', ScrollTrigger.update)`, `gsap.ticker.lagSmoothing(0)`) [V]. It wraps native scroll so sticky/anchors keep working [V]. Disable under reduced-motion; test keyboard and anchor links. |
| 74 | "parallax" | layered translate at different rates | Transform-only; layers move 10-30% slower/faster than scroll via ScrollTrigger scrub, Motion `useScroll`/`useTransform`, or CSS `animation-timeline: scroll()`; avoid `background-attachment: fixed` (broken on iOS); off for reduced-motion and mobile if janky. |
| 75 | "horizontal scroll section" | pinned x-translate | Pin container, translate track by `-(trackWidth - viewport)` with `scrub`; keep vertical fallback on mobile. |
| 76 | "Apple-style scroll where the product stays and text changes" | sticky stage, scroll-scrubbed media | Sticky container (`position: sticky; top:0; height:100vh`), text steps inside, scrub a video or canvas frame sequence (preload JPG/WebP frames, draw by scroll progress) or R3F scene; or ScrollTrigger timeline. |
| 77 | "marquee / infinite ticker" | duplicate track, linear translate | Duplicate content, `translateX(0 -> -50%)` linear infinite, pause on hover, `prefers-reduced-motion` stops it. |

### Micro-interactions and states
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 78 | "hover feels dead", "add hover states" | hover affordance, transitions | `transition` 150-200ms on `transform/box-shadow/color`; `translateY(-2px)`, shadow grows, icon nudges 2-4px, underline-grow; wrap in `@media (hover: hover)`; keep `:focus-visible` ring parity. |
| 79 | "button feels good/satisfying" | press feedback, spring return, state morph | `:active` scale 0.96-0.98 in ~100ms, spring back; inline spinner replaces label with no width jump; success = check icon morph 200ms; ripple only for Material. Haptics are not available on iOS web `[?]`. |
| 80 | "switch/toggle animation" | spring thumb | Thumb animated with `layout` spring or CSS transform 200ms ease-out; track color crossfade; use Radix Switch. |
| 81 | "magnetic button", "cursor follows", "custom cursor" | magnetic pull, pointer-follow, blend cursor | `pointermove` offset toward cursor <= 8-12px with spring (Motion `useSpring` or GSAP `quickTo`); custom cursor `mix-blend-mode: difference`; enable only when `(pointer: fine)`; spotlight: CSS vars + `radial-gradient(circle at var(--x) var(--y), ...)`. |
| 82 | "dock-style magnification" | distance-based scale | `useTransform` of pointer distance to scale 1 -> 1.5, spring smoothing. |
| 83 | "toast/notification" | stacked toasts | Sonner; slide + fade 250ms, auto-dismiss 4s, pause on hover, swipe to dismiss, `aria-live="polite"`. |
| 84 | "loading feels slow/spinner" | skeleton, optimistic UI, perceived performance | Skeletons matching final layout, shimmer = gradient sweep 1.2-1.6s linear (reduced-motion: static), respond < 100ms to input, optimistic updates, Suspense/streaming, blur-up images, reserve space to avoid CLS. Determinate progress bar if > ~1s. |
| 85 | "intro/page-load animation" | orchestrated entrance, preloader | Single choreographed entrance <= 1.2s, stagger hero elements, skip on repeat visits (sessionStorage), never block LCP behind a preloader. |
| 86 | "empty states / error states" | designed states | Each list/table: empty (illustration + one CTA), loading (skeleton), error (message + retry), partial; plus disabled, focus, hover, active. |
| 87 | "chart/graph animation" | draw-on, enter transitions | SVG `pathLength` 0 -> 1 (Motion) or `stroke-dashoffset`; bars grow from baseline with stagger; D3/visx/Recharts built-in transitions; animate once. |
| 88 | "AI chat typing/streaming effect" | token streaming, sticky bottom | Append tokens with a 100ms opacity fade, blinking caret, auto-scroll only while user is at bottom, `aria-live="polite"`. |
| 89 | "animated background (aurora, blobs, particles)" | CSS `@property` gradients, shaders, canvas | Animated gradient via registered `@property` custom props, or WebGL shader (OGL/Three), tsParticles; keep opacity low, pause offscreen, reduced-motion = static. |
| 90 | "line-drawing/SVG animation" | stroke draw-on | `pathLength=1`, animate `stroke-dashoffset`; GSAP DrawSVG (free now); Motion `pathLength`. |

### Accessibility, performance, stack
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 91 | "respect reduced motion", "accessible animations" | `prefers-reduced-motion` | `@media (prefers-reduced-motion: reduce)`: replace translate/scale/parallax with opacity fades or instant; Motion `<MotionConfig reducedMotion="user">` / `useReducedMotion`; keep essential feedback; pause autoplay > 5s (WCAG 2.2.2); no flashing > 3/s. |
| 92 | "janky", "laggy animation" | compositor-only, layout thrash, paint cost | Animate `transform/opacity`; no animated `width/height/top/left/box-shadow blur`; reduce `backdrop-filter` radius and layer count; `content-visibility: auto`; profile in DevTools Performance; test on a mid-range phone; `will-change` only briefly. |
| 93 | "use a component library" | shadcn/ui, Radix, React Aria | shadcn/ui (copy-in components on Radix + Tailwind; `npx shadcn@latest add dialog`), Radix Primitives (unstyled, accessible), don't hand-roll dialogs/menus/selects. |
| 94 | "use Tailwind properly" | Tailwind v4 tokens, `cn()`, `cva` | CSS-first config with `@theme`, design tokens as CSS variables, variants via `cva`, merge with `cn()` (clsx + tailwind-merge), no arbitrary-value sprawl. [M] |
| 95 | "dark/light toggle" | `next-themes`, `color-scheme` | CSS variables per theme, `color-scheme`, no flash of wrong theme (inline script), respect system preference. |
| 96 | "make it accessible" | semantic HTML, keyboard, ARIA, contrast | Landmarks, real buttons/links, visible `:focus-visible`, contrast 4.5:1, labels, alt text, 44px targets, test with keyboard only. |
| 97 | "which animation library" | Motion vs GSAP vs CSS | CSS transitions/`@starting-style`/view transitions for simple and route-level; Motion (`motion/react`, formerly Framer Motion) for React state-driven + layout + gestures; GSAP (+ScrollTrigger, Flip, SplitText; all free since 2025) for timelines and heavy scroll choreography; Lenis for scroll feel; R3F for 3D. Pick one primary, avoid stacking all four. |
| 98 | "make it feel alive but subtle" | ambient micro-motion budget | One signature moment (hero entrance or scroll scene) + consistent hover/press feedback + page transition; everything else static. Motion budget: <= 1 looping animation in view at a time. |

## A2. Motion numbers cheat sheet
| Need | Value | Source |
|---|---|---|
| Micro feedback (press, hover) | 80-200ms | M3 short2-short4 = 100/150/200ms [V]; Apple: feedback should be brief and precise [V] |
| Standard UI transition (menu, tab, fade) | 200-300ms | M3 short4-medium2 [V] |
| Large/enter (modal, page, hero) | 300-500ms enter, ~70% for exit | M3 medium2-long2 [V] |
| Editorial/luxury slow reveal | 600-900ms, expo-out | [M] |
| Stagger step | 40-80ms; total <= ~600ms | [M] |
| Standard easing | `cubic-bezier(0.2,0,0,1)` | material-web tokens [V] |
| Emphasized decelerate (enter) | `cubic-bezier(0.05,0.7,0.1,1)` | [V] |
| Emphasized accelerate (exit) | `cubic-bezier(0.3,0,0.8,0.15)` | [V] |
| Spring (snappy UI) | stiffness 400-600, damping 30-40, mass 1 | [M]; Motion param names and `bounce`/`visualDuration` [V] |
| Spring (playful) | bounce 0.3-0.5 or damping 12-20 | [M] |
| Scroll reveal | translateY 16-24px, 500-700ms, once | [M] |
| Lenis feel | `lerp 0.1` (default) [V]; `duration 1.2` when not using lerp [V] | |
| Parallax | 10-30% rate difference, transform-only | [M] |
| Touch target | >= 44x44px (Apple), 48dp (Material) | [M] |
| Contrast | 4.5:1 body, 3:1 large text/UI | WCAG [M] |

Apple's Motion HIG, short form [V]: add motion purposefully; make it optional (never the only channel for important information); keep feedback motion realistic and tied to gestures; brief and precise feedback; avoid motion on very frequent interactions.

## A3. What AI-slop UI looks like, and how to steer away

**The tells** (agents reproduce the statistical average of their training set):
1. Purple/indigo-to-pink/blue gradient hero. Folk explanation: Tailwind's `bg-indigo-500` default; Adam Wathan joked about it in Aug 2025. The causal claim is unproven (secondary sources only) `[?]`; the pattern itself is real. Anthropic's own prompt names "purple gradients on white backgrounds" as a cliche [V].
2. Inter / Roboto / Arial / system font everywhere (Anthropic lists these; says models also converge on Space Grotesk) [V].
3. The template page: nav, centered hero + "Get started" + "Learn more", 3 feature cards with icons, logo row, testimonials, 3-tier pricing, big CTA band, 4-column footer.
4. Emoji or colored-square Lucide icons as feature icons; rocket/sparkle/lightning.
5. "Pill badge" above the hero ("New: v2 is here"), gradient text on every H1, glow blobs behind cards.
6. Same `rounded-2xl border shadow-lg` card repeated; gray-200 borders; everything symmetric and centered.
7. Glassmorphism everywhere; neon-on-black "techy" default.
8. Every section fades up with the same 0.6s ease; `hover:scale-105` on everything.
9. Copy tells: "Revolutionize", "Seamlessly", "Unlock the power of", "Elevate your", fake "10,000+ users", "Jane Doe, CEO", lorem ipsum, placeholder Unsplash photos.
10. No states: no empty/loading/error, no focus styles, no mobile pass.

**Steering moves** (each becomes a line in the prompt):
- Commit to a direction first: "Aesthetic: editorial, warm paper background, one oxblood accent" beats "modern and clean". Name 2 references and what to borrow from each.
- Specify fonts by name and pairing, specify palette in hex/oklch, forbid the defaults.
- Ask for one memorable idea (a signature interaction or layout move) and discipline everywhere else.
- Demand layout variation: asymmetric grid, one grid-breaking element, different section rhythms.
- Real content: provide actual copy, real numbers, or ask the agent to write specific domain copy; ban lorem and invented stats.
- Atmosphere over flat fills: layered gradients, noise, patterns matched to the concept (Anthropic's cookbook advice [V]).
- Motion with intent: one orchestrated entrance, not scattered fades.
- Verification: screenshot at 375/768/1440 with Playwright, self-critique against the brief, fix, repeat once.

**Paste-ready anti-slop block** (for the pack's "Anti-slop" section):
> Avoid the generic AI look: no purple/indigo gradient hero, no Inter/Roboto/Arial/system fonts, no emoji icons, no centered hero + three identical feature cards, no glow blobs, no gradient text on every heading, no lorem ipsum or invented stats. Choose a distinct aesthetic direction and commit: specific font pairing, restrained palette with one accent, asymmetric layout with one grid-breaking element, one signature motion moment, real copy.

## A4. Skeleton for a great UI build prompt
```
GOAL      One sentence: what this screen/component is for, who uses it.
STACK     Framework + version, styling (Tailwind v4?), component base (shadcn/ui, Radix), animation lib (Motion/GSAP/CSS), what is already installed. "Add no new dependencies except: ..."
DIRECTION Aesthetic in 3 words + 2 references ("Linear-like but warm") translated into: type (families, scale), color (hex/oklch, one accent), spacing/radius/depth.
TOKENS    Fonts, palette ramp, spacing scale, radii, shadows, durations, easings as CSS variables/theme. Components consume tokens only.
STRUCTURE Sections/screens in order, what each must show, responsive behavior at 375 / 768 / 1440.
STATES    Default, hover, focus-visible, active, disabled, loading (skeleton), empty, error, success.
MOTION    Signature moment; entrance; hover/press; transitions between views; scroll behavior. For each: trigger, property, duration, easing/spring, library. Reduced-motion fallback.
CONTENT   Real copy and data (or "write specific copy for <domain>"); image/icon strategy.
AVOID     The anti-slop block (A3), plus anything user hates.
DONE WHEN Keyboard-navigable, contrast 4.5:1, no layout shift, 60fps on a mid phone, screenshots at three widths reviewed against the brief.
ASSUMED   One line listing what was assumed; the agent may push back.
```
Minimal version for the pill (short dictation): GOAL + DIRECTION (resolved vibe words) + MOTION spec + AVOID + ASSUMED.

## A5. Before/after examples (web)
**1. "make the landing page look premium"**
After: `Redesign the landing page to read as premium without adding sections. Restraint over decoration: one accent color on a neutral ramp, section padding 96-128px, display headline 64-88px weight 600 with -0.03em tracking and line-height 1.05, body 17px/1.6 at 60-70ch, 1px hairline borders at ~8% opacity, layered soft shadows (0 1px 2px / 0 12px 32px at 4-8%). Replace emoji/placeholder imagery with real product screenshots in a device frame. Entrance motion 500ms using cubic-bezier(0.05,0.7,0.1,1), staggered 60ms, once, with prefers-reduced-motion fallback. No purple gradients, no Inter, no 3-card feature row. Assumed: Tailwind v4 + existing copy stays.`

**2. "when I click a project card it should kind of morph into the project page"**
After: `Add a shared-element transition from each project card to its detail page. Use the View Transitions API: wrap the router navigation in document.startViewTransition(), give the card image and title view-transition-name: project-img-${id} / project-title-${id} (unique per project, set only on the clicked card), and the same names on the detail hero. Customize ::view-transition-group(*) to 400ms cubic-bezier(0.2,0,0,1); the rest of the page crossfades 200ms. On back navigation reverse it. If startViewTransition is unsupported, navigate instantly. Respect prefers-reduced-motion (crossfade only). If this is a Next.js app and the API is awkward with the router, fall back to Motion layoutId.`

**3. "the animations feel janky and cheap"**
After: `Audit and fix the animations for jank. Find every animation of width, height, top, left or box-shadow and rewrite it with transform and opacity (use FLIP via Motion layout for size changes). Replace linear and default ease with ease-out (cubic-bezier(0.2,0,0,1)) at 150-250ms for UI feedback and springs (stiffness 500, damping 35) for movement. Remove bounce on anything functional. Stagger lists 50ms, cap total at 500ms. Add prefers-reduced-motion handling. Report each change as before/after with the DevTools Performance result for the worst offender.`

**4. "do that Apple scroll thing where the phone stays and the text changes"**
After: `Build a pinned scroll section: a sticky 100vh stage (position: sticky; top: 0) holding the product image/video centered, with 4 text steps that cross-fade as the user scrolls. Use GSAP ScrollTrigger (pin, scrub: 0.5) driving one timeline; scrub the video via currentTime or a preloaded WebP frame sequence on canvas. Smooth scroll with Lenis synced to ScrollTrigger (lenis.on('scroll', ScrollTrigger.update), gsap.ticker.add, lagSmoothing(0)). On mobile or prefers-reduced-motion, collapse to a normal stacked layout. Section height ~400vh. Assumed: React + GSAP installed.`

**5. "the loading feels slow and the button doesn't feel good"**
After: `Improve perceived performance on the submit flow. Replace the spinner with a skeleton matching the final card layout (shimmer 1.4s linear, static under reduced-motion). Make the primary button respond within 100ms: scale 0.97 on :active with spring return, swap label for an inline spinner without changing width, then morph to a check icon on success (200ms). Apply optimistic UI for the list update and reserve image space to prevent layout shift. Don't change the API.`

**6. "make the dashboard like Linear, dark and techy"**
After: `Restyle the dashboard in the spirit of Linear: near-black surfaces (#0b0c0e base, #111316 panels), 1px borders rgba(255,255,255,0.08), text #e6e6e6 / muted #8a8f98, one indigo-free accent (pick a single cool accent and use it only for selection and primary actions), Inter Display-style tight tracking, 13px UI text, mono for IDs and numbers with tabular-nums. Keyboard-first: visible focus rings, a Cmd+K command palette (shadcn Command). Cards get a subtle spotlight hover (radial-gradient following the cursor), transitions 150ms. No glow blobs or gradient fills. Assumed: React + shadcn/ui + Tailwind already present.`

## A6. Pitfalls for pack authors (web)
- Browser support moves: View Transitions same-document is Baseline (Oct 2025) [V]; cross-document, scroll-driven animations (not in all engines when MDN was read: "support has varied" [V]) and `interpolate-size` need a fallback clause or a "check support" instruction.
- `framer-motion` and `motion` are the same lineage; new code imports from `motion/react` [M]. Keep both names in the pack so either spoken name triggers it.
- Say which framework owns routing before suggesting page transitions (Next.js App Router, Astro, Remix, SvelteKit, plain MPA all differ).
- "Smooth" is ambiguous: scroll smoothing (Lenis), animation easing, or performance. Ask the agent to apply the interpretation implied by context and state it in the Assumed line.
- Add the Vercel guidelines and Anthropic's frontend-aesthetics prompt as the base "Anti-slop" text; both are public.

---

# PART B. Game development (Unity, Godot, Unreal, web games)

## B0. Translator rules for this domain
1. **Always carry engine + version + language.** Agents mix APIs across versions (Godot 3 `KinematicBody2D` vs Godot 4 `CharacterBody2D`; Unity `Rigidbody.velocity` renamed `linearVelocity` in Unity 6; UE4 legacy input vs Enhanced Input). If the context (project files, window title) reveals it, inject it; otherwise add "Assumed: <engine> <version>".
2. "Feel" complaints need the named technique plus **exposed tunables** with units and starting values. Never let the agent bury magic numbers.
3. Feel is judged by playing, so every feel prompt ends with how to test it (debug overlay, fixed test scene, record numbers).
4. Make everything frame-rate independent unless told otherwise (fixed timestep for physics, `delta` for everything else).
5. Reference games are strong anchors ("Celeste-tight", "Hollow Knight nail", "Hades dash") but give the measurable translation too.
6. The user's scope stays: "less floaty jump" changes the jump, not the whole controller.

## B1. Vibe dictionary (game dev): 101 entries

### Platformer/character movement feel
Core vocabulary: Steve Swink defines game feel as real-time control of virtual objects in a simulated space with interactions emphasized by polish (the book *Game Feel*, 2008; article https://www.gamedeveloper.com/design/game-feel-the-secret-ingredient [V title]).

| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 1 | "the jump feels floaty" | gravity too low or symmetric; fall gravity multiplier; terminal velocity; time-to-apex | Derive jump from design values: `gravity = 2*h / tApex^2`, `jumpVelocity = 2*h / tApex` (Pittman, GDC 2016 [V title]; formulas M). Apply a heavier gravity when falling (`fallGravityMult 1.5-2.5`), cap fall speed, keep rise time ~0.3-0.45s for a ~3-4 tile jump. Expose `jumpHeight`, `timeToApex`, `fallGravityMult`, `maxFallSpeed`. |
| 2 | "the jump feels heavy/sluggish" | too much gravity, slow rise, no apex hang | Raise jump velocity, reduce `fallGravityMult`, add apex hang (row 6), shorten time to apex. |
| 3 | "I fall off ledges even though I pressed jump" | coyote time (grace jump) | Allow jump for 0.08-0.12s (5-7 frames at 60fps) after leaving a ledge. Celeste: `JumpGraceTime = 0.1` [V]. Start timer when grounded flag turns false without a jump; consume it on jump. Expose `coyoteTime`. |
| 4 | "jump doesn't register if I press a bit early" | jump buffering / input buffer | Remember a jump press for 0.08-0.15s and fire it on landing. Expose `jumpBufferTime`. Read input in `Update`/`_process`, consume in the physics step so no presses are lost. |
| 5 | "I want short hops and full jumps" | variable jump height, jump cut | While button held rise up to `VarJumpTime` (Celeste 0.2s [V]) or on release multiply upward velocity by ~0.4-0.5 (jump cut) / apply extra gravity while ascending without input. Expose `jumpCutMultiplier`. |
| 6 | "I want a little hang at the top" | apex hang, apex modifiers, half-gravity threshold | When `abs(vy) < threshold` and jump held, use ~0.5x gravity (Celeste `HalfGravThreshold = 40` [V]); optionally boost air acceleration at apex. Expose `apexThreshold`, `apexGravityMult`. |
| 7 | "controls feel slippery/icy" | too little friction/deceleration; accel vs decel asymmetry | Separate `acceleration` and `deceleration`; stopping faster than starting; extra `turnAcceleration` when reversing. Celeste: `RunAccel 1000`, `RunReduce 400`, `MaxRun 90` [V]. |
| 8 | "controls feel stiff/robotic" | instant velocity set; no acceleration curve | Ramp to max speed over 0.05-0.15s with ease-out (`move_toward`/`MoveTowards`), analog stick scaling, small deadzone. |
| 9 | "turning around feels bad" | skid/turn-around acceleration | Boosted deceleration when input opposes velocity, optional skid animation and dust, speed floor. |
| 10 | "air control is weird" | air acceleration multiplier | `airControlMult` 0.5-0.8 of ground accel (Celeste `AirMult = 0.65` [V]); do not zero horizontal control mid-air unless intended. |
| 11 | "tight", "snappy", "responsive" controls | low input latency, high accel, no animation lock | Input -> velocity change in the same frame, small buffers, no wind-up before movement starts, cancel recovery into movement, no smoothing on input itself. |
| 12 | "weighty", "heavy" character | slower accel, landing recovery, camera and audio feedback | Lower acceleration, landing squash + dust + low thud, tiny screen shake on land, heavier fall gravity, longer turn-around; don't increase input latency. |
| 13 | "I get caught on corners" | corner correction, ledge forgiveness | Nudge the player up to N pixels around a ceiling or ledge corner when blocked by a small overlap. Celeste `UpwardCornerCorrection = 4`, `DashCornerCorrection = 4` [V]. Expose in pixels or world units. |
| 14 | "gets stuck on slopes/steps/small bumps" | slope limit, step height, floor snap | Godot: `floor_max_angle`, `floor_snap_length`, `move_and_slide()`; Unity `CharacterController.slopeLimit/stepOffset`; Unreal `CharacterMovement.MaxStepHeight`, `WalkableFloorAngle`. [M] |
| 15 | "dash feels weak/floaty" | fixed-speed dash, freeze frames, end-dash speed, cooldown | Constant speed for fixed time (Celeste `DashSpeed 240`, `DashTime 0.15`, `DashCooldown 0.2`, `EndDashSpeed 160` [V]), brief freeze at start (Celeste calls `Celeste.Freeze(.05f)`, about 3 frames, when a dash begins [V]), 8-way input snap, preserve some speed at end, afterimage trail. |
| 16 | "wall jump / wall slide" | wall slide speed cap, wall coyote, input lock | Cap fall speed on wall, brief horizontal input lock after kick-off (Celeste `WallJumpForceTime 0.16` [V]), wall coyote 0.1s, kick-off speed. |
| 17 | "it plays different at 144Hz / on my laptop" | frame-rate dependence; fixed timestep; delta time | Gameplay physics in fixed step (`FixedUpdate` / `_physics_process`), render interpolation, never multiply by `dt` twice or use per-frame `lerp(a,b,0.1)`. Gaffer "Fix your timestep" https://gafferongames.com/post/fix_your_timestep/ [V resolves]. |
| 18 | "character/camera jitters" | physics vs render update order, interpolation | Move physics bodies in the physics step; move the camera in `LateUpdate` (Unity) / after physics; enable Rigidbody interpolation or engine physics interpolation `[?: Godot 4.3+]`. |
| 19 | "feels disconnected from the animation" | logic drives animation, not vice versa; root motion tradeoffs | State machine drives animation; avoid root motion for twitch-responsive movement; animation events only for hit frames; allow canceling recovery. |
| 20 | "momentum / keeps speed when jumping" | momentum conservation, jump horizontal boost | Keep horizontal velocity through jumps, add small boost on jump (Celeste `JumpHBoost 40` [V]); no instant clamp at takeoff. |
| 21 | "a double jump / air dash / glide" | air jumps, ability charges | `maxAirJumps`, reset on ground/wall; reduced second-jump height; glide = capped fall speed while held. |

### Juice, feedback, "feels good"
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 22 | "make it juicy", "add game feel", "more satisfying" | juice: redundant, layered feedback on every action | For each core action add: sound, particle burst, squash/stretch, easing (tween, never snap), screen shake, flash, camera nudge, UI pop. Make each channel scalable by one `juiceIntensity` and toggleable. "Juice it or lose it" (Jonasson and Purho) [V title]. |
| 23 | "make hits feel good/crunchy" | hit-stop (hit pause/hit freeze), hit flash, knockback, shake, layered SFX | On hit: freeze attacker and victim 2-6 frames (light) up to ~8-12 (heavy), 1-3 frames white flash, knockback impulse, directional shake, particles at contact point, 2-3 layered SFX with pitch variation +/-8%. Expose `hitStopMs`, `shakeTrauma`, `knockback`. [M; Vlambeer talk [V title]] |
| 24 | "screen shake" | trauma-based shake, directional shake, decay | `trauma` 0..1 added per event, decays linearly; offset/rotation = `trauma^2` x Perlin noise x max (Eiserloh GDC 2016 `[M]`); shake along impact direction (Celeste `DirectionalShake(dir, .1f)` [V]). Cinemachine Impulse in Unity [V URL]. Add a player setting to reduce it. |
| 25 | "squash and stretch" | scale animation preserving volume | Stretch tall on jump, squash wide on land, return to `(1,1)` in 0.1-0.2s with ease-out; keep `x*y ~ 1`; scale the visual, never the collider. Celeste source [V]: jump sets sprite scale `(0.6, 1.4)` plus a dust burst; spring bounce `(0.5, 1.5)` plus an upward `DirectionalShake(.1f)` and rumble; side bounce `(1.5, 0.5)` plus a sideways shake. Landing squash value not read; `(1.3-1.4, 0.6-0.7)` is a typical starting point [M]. |
| 26 | "hit flash" | sprite flash shader | Override sprite to white (or tint) for 1-3 frames (0.05-0.1s) via shader parameter or material swap. |
| 27 | "slow-mo on kill / bullet time" | time scale dip, unscaled time for UI | `Time.timeScale` (Unity) / `Engine.time_scale` (Godot) to 0.1-0.3 for 0.1-0.4s then ease back; use unscaled time for UI and audio ducking. |
| 28 | "camera punch/kick/zoom on impact" | FOV/ortho impulse | 1-3% FOV or ortho-size impulse + ease-out recovery over 0.15-0.3s. |
| 29 | "feels dead/lifeless" | missing ambient feedback | Idle animation, ambient particles, parallax layers, UI tweens, footsteps and landing sounds, camera breathing. Order of impact: audio, hit-stop, particles, animation. |
| 30 | "pickups/coins feel good" | reward feedback chain | Pitch-rising SFX on streak, particle burst, magnet pull to player, floating +N, HUD counter tween with a pop. |
| 31 | "more impactful bullets/weapons" | recoil, muzzle flash, shell ejection, kick | Vlambeer list [V title]: muzzle flash, recoil on gun and camera, screen shake, bullet impact particles, screen punch, sleep (hit-stop). |
| 32 | "animations feel stiff" | anticipation, follow-through, easing | Add anticipation frames, ease-out on strikes, overshoot/settle on stops; use tweens (DOTween in Unity, Godot `Tween` [V], `LeanTween`). |
| 33 | "sound feels flat" | layering, variation, ducking | 2-3 layers per impact (transient, body, tail), +/-5-10% pitch and round-robin variation, low-pass on damage, ducking. FMOD/Wwise or engine audio buses. |
| 34 | "particles/VFX" | burst emitters, pooling | One-shot bursts, pooled; Unity Particle System/VFX Graph, Godot `GPUParticles2D`, Unreal Niagara. |

### Combat
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 35 | "hit detection is bad/unfair" | hitbox vs hurtbox, active frames, sweep/continuous collision | Separate attack volumes (hitboxes) from vulnerable volumes (hurtboxes); enable hitboxes only on active frames; one hit per target per swing; swept/continuous collision for fast projectiles; draw boxes in a debug view. |
| 36 | "I want to dodge with invincibility" | i-frames (invincibility frames) | Disable hurtbox damage for N frames during the dodge (typically 8-20 frames at 60fps; tune per game `[M]`), separate from recovery frames; expose `iFrameStart`, `iFrameDuration`, `recovery`. |
| 37 | "attacks feel clunky / can't cancel" | animation cancel, cancel windows, input buffering during recovery | Define startup / active / recovery frames; allow cancel into dodge or next attack after the active window; buffer input during recovery. Expose frame data in a data asset. |
| 38 | "can't tell what the enemy will do" | telegraphing, anticipation, tells | Wind-up 0.3-0.8s with a distinct visual and audio cue, readable silhouette, distinct color flash for unblockable, a punish window after the attack. |
| 39 | "enemies keep interrupting me / can't stagger" | poise, super armor / hyper armor, hit reactions | Poise meter that absorbs hits; stagger when depleted; super armor during specific frames; flinch animation only below the threshold. |
| 40 | "combat feels floaty/no weight" | hit-stop, animation timing, attack lunge, knockback | Fast strike, slow recovery curve; hit-stop; lunge/step-in on attack (attack magnetism); knockback with decay; sound weight. |
| 41 | "parry/block" | parry window, perfect block, riposte | Parry active for ~6-12 frames (0.1-0.2s) `[M]`; success: freeze + spark + stagger enemy + damage window; failed parry still chips/blocks. |
| 42 | "aim assist / lock-on" | target lock, soft lock, aim magnetism, friction | Soft lock to nearest target in cone; slow sensitivity when crosshair crosses a target; bullet magnetism angle <= few degrees; allow disable. |
| 43 | "combos" | chain windows, cancel tree, buffer | Combo state machine with timed windows (0.2-0.4s) between hits; buffered next input; reset on idle. |
| 44 | "projectiles" | hitscan vs projectile, speed, lead, pooling | Specify speed, gravity, lifetime, collision layers, pierce; pool them. |
| 45 | "stamina / cooldown / resource gating" | resource economy of actions | Stamina drain per action, regen delay (0.5-1s), exhaust state; cooldowns shown in HUD. |
| 46 | "boss fight" | phases, pattern library, telegraphs, enrage | HP-threshold phases, weighted pattern selection with anti-repeat (same attack at most twice), clear tells, 1-2 punish windows per pattern, arena hazards, cheap death-to-retry loop. |
| 47 | "difficulty is off" | difficulty curve, flow channel, dynamic difficulty, assist options | Data-drive enemy HP/damage/speed; sawtooth curve (hard -> relief -> harder); optional assist toggles; log deaths per room to tune. |

### Camera
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 48 | "camera feels stiff/jerky" | damped follow, smoothing | Unity Cinemachine Position Composer damping [V URL]; Godot `Camera2D.position_smoothing_enabled/speed` [V URL]; hand-rolled: exponential smoothing `pos += (target-pos) * (1 - exp(-k*dt))`, never `lerp(a,b,0.1)` per frame (frame-rate dependent). |
| 49 | "camera should show where I'm going" | look-ahead | Offset camera toward facing/velocity direction, smoothed, ~1-2 character widths; Cinemachine `Lookahead Time/Smoothing` [V URL, M details]. |
| 50 | "camera moves on every tiny step" | dead zone, soft zone | Screen-space rectangle where target moves without camera motion (dead zone) and a larger area where the camera eases (soft zone); Cinemachine Position Composer; Godot drag margins on `Camera2D`. |
| 51 | "camera clips into walls" | camera collision, deocclusion, spring arm | Cinemachine Deoccluder/Confiner, Godot `SpringArm3D`, Unreal `SpringArm` with probe channel. |
| 52 | "camera should stay in the room / level bounds" | confiner, camera limits | Cinemachine Confiner 2D, Godot `Camera2D.limit_left/right/top/bottom`; room-snap transitions with 0.3-0.5s ease. |
| 53 | "keep all players in frame" | target group, dynamic zoom | Cinemachine Target Group, zoom by max distance with smoothing and min/max zoom. |
| 54 | "pixel art jitter / shimmering" | pixel snapping, integer scaling | Snap camera to pixel grid, integer scale, `PixelPerfectCamera` (Unity URP 2D), Godot stretch mode `canvas_items` + 2D pixel snap; render to low-res target. |
| 55 | "third-person camera" | orbit, over-the-shoulder, auto-recenter | Pitch limits, sensitivity, recenter delay, collision probe; Cinemachine Orbital Follow / Third Person Follow. |

### AI
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 56 | "enemies are dumb" | needs a decision architecture: state machine, behavior tree, utility AI, GOAP | Pick by complexity. FSM (idle/patrol/chase/attack/flee) for <= ~6 states; behavior tree (selector/sequence/decorators/blackboard) for reactive layered logic (Unreal BT + Blackboard [V URL]); utility AI (score actions with response curves, Dave Mark [V title]) for believable weighing; GOAP (goals, actions with preconditions/effects, A* planner, Orkin F.E.A.R. [V resolves]) for emergent plans; Godot: LimboAI/Beehave addons `[?]`. |
| 57 | "enemies gang up / surround / flank" | attack tokens, squad AI, formations, influence maps | A director grants N attack tokens (2-3 attackers at once); others circle at ring distance; flank by assigning slots around the target. |
| 58 | "enemies get stuck / path badly" | navmesh, A*, steering, local avoidance | Unity AI Navigation NavMeshSurface/NavMeshAgent [V URL], Godot `NavigationAgent2D/3D` [V URL], Unreal NavMesh + `MoveTo`; A* on grids (Red Blob [V]); path smoothing; RVO/ORCA avoidance; repath on a timer not per frame. |
| 59 | "enemies should move naturally / flock" | steering behaviors: seek, flee, arrive, pursuit, wander, separation, alignment, cohesion | Reynolds steering https://www.red3d.com/cwr/steer/ [V resolves]; combine weighted forces; cap `maxSpeed`, `maxForce`. |
| 60 | "enemies see me through walls / notice too perfectly" | perception: FOV cone, LOS raycast, hearing, memory | Vision cone (angle + range + raycast), noise events with radius, last-known-position, alert states (idle -> suspicious -> alert -> search -> return), reaction delay 0.2-0.5s. Unreal AI Perception. |
| 61 | "AI is too perfect/aimbot" | intentional imperfection | Aim error cone shrinking over time, reaction latency, miss first shots, limited info; avoid cheating AI unless a deliberate difficulty mode. |
| 62 | "NPC routines" | schedules, smart objects, blackboards | Time-of-day schedule table, smart-object interaction slots, state per NPC in a blackboard. |
| 63 | "wave spawns / AI director" | spawn budget, intensity curve | Director with spawn credits per wave, intensity pacing (build-up, peak, relax), spawn outside camera. |
| 64 | "RTS units pathing / crowd" | flow fields, formations | Flow field or Dijkstra map for many units; group move formations; avoid per-unit A*. |

### Level design and pacing
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 65 | "level is boring/confusing" | critical path, landmarks, leading lines, gating, blockout | Greybox first; add landmarks, light and leading lines for wayfinding; alternate tension and rest beats; teach a mechanic safely, then twist, then combine (Nintendo-style four-beat introduction). |
| 66 | "teach the player without text" | environmental teaching, safe-first-use | Introduce the mechanic where failure is harmless, then raise stakes; no tutorial popups longer than a line. |
| 67 | "open world feels empty" | point-of-interest density, reveal/occlude terrain | POIs visible from the previous POI, varied terrain to hide-and-reveal, reward density tuned by travel time (e.g. something notable every 30-60s of travel `[M]`). |
| 68 | "metroidvania map / backtracking" | ability gating, interconnected map, shortcuts, loops | Hard gates (abilities) and soft gates (skill), unlock shortcuts that loop back to save rooms, map screen and markers, fast travel after midgame. |
| 69 | "levels should be procedural" | procedural generation: BSP, cellular automata, Wave Function Collapse, room templates | Hand-authored chunks stitched by a seeded generator; guarantee solvability (path check); seed displayed for bug repro. |
| 70 | "difficulty ramp / pacing" | flow, sawtooth curve | Introduce, test, vary; relief rooms; checkpoint spacing 1-3 minutes of play. |
| 71 | "secrets / reward exploration" | breadcrumbs, optional challenge | Visible-but-unreachable rewards, off-path rooms, subtle cues. |

### Progression and economy
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 72 | "progression feels flat/unrewarding" | core loop vs meta loop, XP curve, power curve | Define the loop (action -> reward -> upgrade -> harder action); XP curve `xpToNext = base * level^1.5`; unlock new verbs not only numbers every N levels. |
| 73 | "loot" | weighted loot table, rarity tiers, pity timer | Weighted random with rarity tiers (common ... legendary), bad-luck protection counter, data-driven tables (ScriptableObject / Resource / DataAsset). |
| 74 | "economy balance" | sinks and faucets, soft vs hard currency | Track income vs spend per hour; add sinks; log in a spreadsheet; tune via data not code. |
| 75 | "it's grindy" | diminishing returns, catch-up, variable reward | Reduce repeat cost, add catch-up for new players, variable-ratio rewards, milestone bonuses. |
| 76 | "build variety", "synergies" | stackable modifiers, tags, rarity weights | Items/upgrades as data with tags; modifier stack (add, multiply, override order); synergy rules by tag; pick-1-of-3 offers. |
| 77 | "save/load" | serialization, versioned save, autosave at checkpoints | JSON or binary with `version` field, migrate old saves, atomic write (temp file then rename), save slots. |
| 78 | "balance numbers / tweak without recompiling" | data-driven design | Put all tunables in a data asset (Unity `ScriptableObject`, Godot `Resource` with `@export`, Unreal `DataAsset`/`DataTable`), add a runtime debug panel. |

### UI/UX in games
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 79 | "HUD cluttered" | contextual HUD, diegetic UI, safe zones | Show on demand, fade when idle, 5-10% safe margins for TVs, group by priority, scale with DPI (Unity Canvas Scaler, Godot Control anchors/containers, Unreal UMG DPI scaling). |
| 80 | "menus bad with controller" | focus navigation, default selection, input prompts | Explicit focus neighbors, default-selected element, device-aware button glyphs, rebindable controls (Unity Input System, Godot InputMap, Unreal Enhanced Input [V URL]). |
| 81 | "UI animations" | tweened UI, ease-out-back pop, unscaled time | Panels in/out 150-250ms ease-out, count-up numbers, unscaled time for pause menu. |
| 82 | "accessibility options" | remapping, hold-vs-toggle, subtitles, colorblind, reduce shake | Settings: remap, toggles for hold inputs, subtitle size, colorblind palette, screen-shake and flash sliders, assist modes. |
| 83 | "damage numbers/health bars readability" | floating text, color and size encode info | Pool floating text; crit = larger + color; health bar with delayed "chip" bar for recent damage. |

### Networking
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 84 | "multiplayer is laggy/rubber-banding" | client-side prediction, server reconciliation, entity interpolation | Client applies inputs immediately, server is authoritative and replies with state + last processed input, client re-simulates unacknowledged inputs; render remote entities ~100ms in the past, interpolated between snapshots. Gambetta https://www.gabrielgambetta.com/client-side-prediction-server-reconciliation.html [V resolves]. |
| 85 | "hits don't register online" | lag compensation, server-side rewind | Server rewinds target hitboxes to the shooter's perceived time (bounded, e.g. <= 200ms). Overwatch netcode talk [V title]; Valve Source networking wiki [M]. |
| 86 | "fighting game online", "rollback" | rollback netcode, GGPO, determinism, input delay | Deterministic simulation, save/load full state per frame, predict remote input, roll back and re-simulate on mismatch; 1-3 frames of input delay + rollback. GGPO https://github.com/pond3r/ggpo [V]; Infil https://words.infil.net/w02-netcode.html [V]. Needs fixed-point or deterministic floats. |
| 87 | "stop cheaters" | server authority, validation | Never trust client state; validate movement speed, cooldowns, hits server-side. |
| 88 | "which networking stack" | engine netcode options | Unity: Netcode for GameObjects / Netcode for Entities, Mirror, Fish-Net, Photon; Godot: `MultiplayerAPI`, RPCs, `MultiplayerSynchronizer/Spawner`; Unreal: built-in replication (actor replication, RPCs, relevancy); web: Colyseus/WebSockets/WebRTC. [M] |
| 89 | "networked physics" | snapshot interpolation, authority handoff | Gaffer's networked physics series (e.g. https://gafferongames.com/post/networked_physics_in_virtual_reality/ [V resolves]); give clients authority over held objects, snapshots at 10-20Hz + interpolation. |

### Performance
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 90 | "lags when lots of bullets/enemies spawn" | object pooling, GC spikes, pre-warm | Pool projectiles/VFX/enemies instead of Instantiate/Destroy. Unity `UnityEngine.Pool.ObjectPool<T>` [V URL] with `Get/Release`, pre-warm on load; Godot: reuse nodes (no built-in pool); Unreal: custom pool or plugin `[M]`. Check GC alloc in Profiler. |
| 91 | "FPS is low" | profile first; draw calls, overdraw, batching, instancing | Budget 16.6ms at 60fps; profile (Unity Profiler/Frame Debugger, Godot Profiler/Monitors, Unreal Insights/`stat unit`); batching (SRP Batcher, GPU instancing, atlases), Godot `MultiMeshInstance` [V URL], reduce overdraw and shadow cost. |
| 92 | "big scenes / far objects" | LOD, culling, HLOD, streaming | LOD groups, frustum/occlusion culling, Unreal Nanite [V URL] / World Partition, imposters, streaming. |
| 93 | "hitches / long load times" | async loading, shader precompile | Addressables (Unity), `ResourceLoader.load_threaded_request` (Godot), async streaming + PSO cache (Unreal); warm shaders at load. |
| 94 | "mobile gets hot/drains battery" | frame cap, overdraw, texture compression | Cap 30/60fps, ASTC textures, fewer realtime lights, avoid full-screen post effects. |
| 95 | "web game stutters" | rAF loop, canvas vs WebGL/WebGPU, sprite batching, garbage | `requestAnimationFrame` + fixed timestep accumulator; PixiJS/Phaser batching; texture atlases; avoid per-frame allocations; Web Audio for sound; Rapier/Matter.js for physics. |

### Genre terms
| # | User says | Precise terms | Tell the agent |
|---|---|---|---|
| 96 | "roguelike" vs "roguelite" | Berlin Interpretation vs meta-progression | Roguelike: procedural levels, permadeath, turn-based, grid, resource management (http://www.roguebasin.com/index.php/Berlin_Interpretation [V]). Roguelite (Hades, Dead Cells, Slay the Spire-like): runs reset, persistent meta-progression between runs. Ask which. |
| 97 | "metroidvania" | ability-gated interconnected map | Backtracking with new traversal abilities, map and save rooms, shortcut loops (see row 68). |
| 98 | "soulslike" | stamina-based deliberate combat, checkpoint bonfires, corpse run, telegraphed enemies | Stamina for attack/dodge/block, lock-on, roll with i-frames, punishing but fair (telegraphs), checkpoints that respawn enemies, lose-currency-on-death with a recovery run. |
| 99 | "bullet hell", "shmup" | danmaku patterns, tiny hitbox, graze | Hitbox much smaller than sprite (shown), pattern generators (spiral, ring, aimed), graze scoring, bombs, pooling thousands of bullets. |
| 100 | "survivors-like" (Vampire Survivors) | auto-attack hordes, per-run upgrades | Auto-firing weapons, XP gems + level-up pick-1-of-3, escalating spawn waves, hundreds of pooled enemies, data-driven weapons. |
| 101 | "deckbuilder", "auto battler", "idle", "looter-shooter", "extraction", "boomer shooter", "immersive sim", "tower defense" | genre contracts | Name the genre contract the agent must honor (e.g. extraction = bring-in, risk, extract-or-lose; idle = offline progress + exponential costs; boomer shooter = fast, no regen, no ADS). One line per genre in the pack. |

## B2. Reference numbers

**Celeste player constants** [V: read from the official source, https://github.com/NoelFB/Celeste, `Source/Player/Player.cs`]. Units are game pixels and seconds; Celeste renders at a small native resolution, so scale to your own units.

| Constant | Value | Meaning |
|---|---|---|
| `Gravity` | 900 | downward accel |
| `MaxFall` / `FastMaxFall` | 160 / 240 | terminal fall speed / holding down |
| `HalfGravThreshold` | 40 | apex: half gravity when `abs(vy)` under this and jump held |
| `JumpSpeed` | -105 | initial jump velocity |
| `VarJumpTime` | 0.2 | how long holding jump keeps upward speed |
| `JumpGraceTime` | 0.1 | coyote time (6 frames at 60fps) |
| `JumpHBoost` | 40 | horizontal boost added on jump |
| `MaxRun` / `RunAccel` / `RunReduce` | 90 / 1000 / 400 | top speed / accel / decel over max |
| `AirMult` | 0.65 | air accel multiplier |
| `UpwardCornerCorrection` | 4 px | ceiling corner nudge |
| `WallJumpForceTime` | 0.16 | input lock after wall jump |
| `DashSpeed` / `DashTime` / `DashCooldown` / `EndDashSpeed` | 240 / 0.15 / 0.2 / 160 | dash |
| Freeze on dash begin | `Celeste.Freeze(.05f)` | hit-stop-style freeze, ~3 frames |

Jump buffer in Celeste: I could not read its input class (the path in the repo differed), so a ~0.08s buffer is `[?]` from memory. Use 0.08-0.15s as the generic range.

**Quick feel ranges** (starting points, all `[M]` community rules of thumb, tune by playing):
| Feel | Range |
|---|---|
| Coyote time | 0.06-0.12s |
| Jump buffer | 0.08-0.15s |
| Hit-stop | light 2-4 frames, heavy 6-12 frames (~35-200ms) |
| Hit flash | 1-3 frames |
| Screen shake duration | 0.1-0.3s, decays; trauma exponent 2-3 |
| Time-to-apex | 0.3-0.5s for a tall jump |
| Fall gravity multiplier | 1.5-2.5x rise gravity |
| Ground accel to max speed | 0.05-0.15s (snappy) up to 0.3s (heavy) |
| Camera follow smoothing | `smoothTime` 0.1-0.3s |
| Look-ahead | 1-2 character widths, smoothed |
| Telegraph (wind-up) | 0.3-0.8s regular, up to 1.2s heavy |
| Parry window | 6-12 frames |
| Client interpolation delay | ~100ms (two snapshots at 20Hz) |
| Fixed physics step | 60Hz (0.0167s) typical; Unity default is 50Hz (0.02s) |

**Tunables to expose (name them in the prompt)**
- Jump: `jumpHeight`, `timeToApex`, `fallGravityMult`, `maxFallSpeed`, `coyoteTime`, `jumpBufferTime`, `jumpCutMultiplier`, `apexThreshold`, `apexGravityMult`, `maxAirJumps`.
- Run: `maxSpeed`, `acceleration`, `deceleration`, `turnAcceleration`, `airControlMult`.
- Hit: `hitStopMs`, `hitFlashMs`, `knockbackForce`, `shakeTrauma`, `shakeDecay`, `iFrameDuration`.
- Camera: `smoothTime`, `lookAheadDistance`, `lookAheadSmoothing`, `deadZoneSize`, `softZoneSize`.
- AI: `sightRange`, `sightAngle`, `reactionDelay`, `attackTokens`, `repathInterval`.
- Place them in one asset (Unity `ScriptableObject`, Godot `@export` Resource, Unreal `DataAsset` or `UPROPERTY(EditAnywhere)`), editable at runtime for playtesting.

## B3. How agents typically fail on game code (put the counter in the prompt)
| Failure | Counter-instruction |
|---|---|
| Per-frame `lerp(a,b,0.1)` smoothing and movement that depends on frame rate | "Frame-rate independent: fixed timestep for physics, exponential smoothing or `SmoothDamp` for follow." |
| Physics in `Update`, input polled in `FixedUpdate` (missed presses) | "Read input in `Update`/`_process`, apply movement in `FixedUpdate`/`_physics_process`." |
| Magic numbers inline | "Every tuning value is an exposed field with a unit comment and default." |
| `Instantiate/Destroy` per bullet, `GetComponent`/`FindObjectOfType` per frame, string tag compares | "Pool; cache references; no per-frame allocations." |
| Wrong API generation (Godot 3 vs 4, Unity old vs new Input System, `velocity` vs `linearVelocity`, UE legacy input) | "Target <engine> <exact version>; verify API names against that version's docs." |
| Rewrites the whole controller for a small feel change | "Change only <script>; keep the public API; show a diff." |
| Teleports/snaps instead of tweening, no easing | "Use tweens with an easing curve; no linear snaps." |
| Skips the test | "Add a debug overlay (velocity, grounded, timers) and a test scene with a known jump gap." |
| Overbuilds systems (event bus, ECS) for a small ask | "Smallest change that achieves the feel; no new architecture." |

## B4. Skeleton for a great game-dev prompt
```
ENGINE     Engine + exact version + language (+ render pipeline / physics: "Unity 6000.x C#, URP 2D, Rigidbody2D"; "Godot 4.x GDScript, CharacterBody2D"; "UE 5.x C++, Enhanced Input"; "Phaser 3 + TypeScript").
GAME       One line: genre, camera, core loop. Reference games for the target feel.
FILES      Script/scene/class names involved ("Player.cs, PlayerData.asset").
CURRENT    What happens now, in observable terms (and numbers if known: "jump peaks ~0.8s, falls at the same speed").
WANT       Desired feel in player words AND the named technique(s): "tighter jump: coyote time, jump buffer, variable height, faster fall (Celeste-like)".
TUNABLES   List of exposed parameters with units and starting values; where they live (data asset / inspector); runtime-editable.
CONSTRAINTS Fixed timestep and frame-rate independence; input system in use; no new packages; no per-frame allocations; keep public API.
TEST       Debug overlay, test scene, expected numbers ("full jump 4 tiles, short hop 1.5"), manual playtest checklist, at 60 and 144 Hz; unit/play-mode tests where cheap.
OUT        What not to touch.
ASSUMED    One line of assumptions (engine version, input system) the agent may challenge.
```
Minimal pill version: ENGINE + WANT (technique names) + TUNABLES + TEST + ASSUMED.

## B5. Before/after examples (game)
**1. "the jump feels floaty" (Godot 4)**
After: `Godot 4.x GDScript, CharacterBody2D player in player.gd. The jump is floaty: gravity is symmetric and fall speed is low. Rework the jump so it is defined by jumpHeight and timeToApex (gravity = 2*jumpHeight/timeToApex^2, jumpVelocity = 2*jumpHeight/timeToApex), add fallGravityMult (~2.0) while descending, maxFallSpeed cap, variable jump height (cut upward velocity by 0.5 on release), coyote time 0.1s and jump buffer 0.1s. Export all of these with units, start with jumpHeight 64px and timeToApex 0.35s, keep movement in _physics_process and read input in _process. Add a debug label showing velocity.y, grounded, coyote and buffer timers. Don't touch horizontal movement. Assumed: Godot 4.3+.`

**2. "make the hits feel good" (Unity 2D melee)**
After: `Unity 6 C#, 2D melee in PlayerAttack.cs and Enemy.cs. Add impact feedback on every confirmed hit, each independently tunable in a HitFeedback ScriptableObject: hit-stop (freeze both fighters via a coroutine, 60ms light / 110ms heavy, using unscaled time so UI and audio are unaffected), 2-frame white flash on the victim, knockback impulse with decay, directional camera shake via Cinemachine Impulse in the hit direction, a particle burst at the contact point from a pool, and two layered SFX with +/-8% pitch variation. Add a global juiceIntensity multiplier and a "reduce screen shake" setting. Don't change damage logic. Test: a dummy enemy scene, toggle each effect in the inspector.`

**3. "the camera feels janky" (Unity + Cinemachine)**
After: `Unity 6, Cinemachine 3.x, 2D side-scroller. The camera snaps and jitters when the player runs and jumps. Use a CinemachineCamera with Position Composer: damping ~0.25s horizontally and 0.5s vertically, look-ahead in the facing direction (about 1.5 character widths, smoothed), a dead zone around the player (0.15 x 0.2 of screen) and a soft zone beyond it, and a 2D Confiner for the level bounds. Make sure the player moves in FixedUpdate with Rigidbody2D interpolation on, and Cinemachine updates in LateUpdate (Blend Update Method: Smart or Late). Expose these as serialized values. If any pixel-art jitter remains, add PixelPerfectCamera snapping.`

**4. "the enemies are dumb" (Unreal)**
After: `UE 5.x, C++ AIController with a Behavior Tree and Blackboard. Enemies currently run straight at the player. Replace with: perception (AI Perception sight cone 90 deg, 1500uu, hearing from noise events), a state flow Patrol -> Suspicious -> Chase -> Attack -> Search (last-known position, 5s) -> Return, a BT with selector/sequence and decorators on Blackboard keys, 0.3s reaction delay, an attack-token system letting max 2 enemies attack at once while others circle at 600uu, and a short telegraph before melee attacks. Expose the values on a DataAsset. Use the NavMesh and EQS for flanking positions. Keep the existing enemy Blueprint API.`

**5. "multiplayer is laggy" (Unity Netcode, shooter)**
After: `Unity 6, Netcode for GameObjects, server-authoritative 1v1 shooter. Remote players jitter and local movement rubber-bands. Implement client-side prediction with server reconciliation for the local player (tag inputs with sequence numbers, server returns state + last processed input, client replays unacknowledged inputs), and entity interpolation for remote players (render ~100ms in the past between the last two snapshots). Tick at 30-60Hz with a fixed network tick; add server-side lag compensation for hitscan with a max rewind of 200ms. Add a debug overlay: RTT, jitter, reconciliation error, buffer depth, plus a simulated 100ms latency / 2% loss toggle for testing.`

**6. "game lags when there are lots of bullets" (Unity / any)**
After: `Unity 6 C#. Frame time spikes when the player fires the shotgun. Profile first (Profiler: GC.Alloc, Instantiate cost) and report the top 3 costs. Then replace Instantiate/Destroy of bullets and hit particles with UnityEngine.Pool.ObjectPool<T> (pre-warm 200, max 500), cache component references, remove per-frame allocations in Bullet.Update, and use a single manager loop for bullets instead of one Update per bullet if the profile shows it matters. Keep the behavior identical. Success: no GC.Alloc in the firing path and frame time under 16.6ms with 300 active bullets.`

## B6. Engine API quick map (for the router and for fact-checking agent output)
| Concept | Unity (6000.x) | Godot 4.x | Unreal 5.x |
|---|---|---|---|
| Fixed physics step | `FixedUpdate`, `Time.fixedDeltaTime` (default 0.02) | `_physics_process(delta)` | `Tick` with sub-stepping / Chaos substepping `[M]` |
| Character body | `CharacterController`, `Rigidbody2D` (`linearVelocity` in Unity 6; `velocity` before) | `CharacterBody2D/3D`, `velocity`, `move_and_slide()` (no args in 4.x) [V page] | `ACharacter` + `CharacterMovementComponent` (`JumpZVelocity`, `GravityScale`, `AirControl`, `MaxAcceleration`, `BrakingDecelerationWalking`) [M] |
| Input | Input System package (`InputAction`) | `Input`, `InputMap` | Enhanced Input [V URL] |
| Data assets | `ScriptableObject` | `Resource` + `@export` | `UDataAsset`, `DataTable` |
| Camera | Cinemachine 3.x (Position Composer, Impulse) [V] | `Camera2D` (smoothing, drag margins, limits) [V] / `SpringArm3D` | `SpringArm`, Camera Manager |
| Tweening | DOTween / LeanTween (3rd-party) | `Tween` (`create_tween()`) [V page] | Timelines / `FInterp*` helpers |
| Pooling | `UnityEngine.Pool.ObjectPool<T>` [V] | manual | manual / plugin |
| AI | NavMesh (AI Navigation 2.0 [V]), Behavior package `[?]` | `NavigationAgent2D/3D` [V], addons LimboAI/Beehave `[?]` | Behavior Tree + Blackboard + EQS [V], State Tree, AI Perception |
| Abilities/combat data | DIY / ScriptableObjects | DIY / Resources | Gameplay Ability System [V URL] |
| Particles | Particle System, VFX Graph | `GPUParticles2D/3D` | Niagara |
| Hit-stop / slow-mo | `Time.timeScale`, unscaled time for UI | `Engine.time_scale` | Global Time Dilation |
| Netcode | NGO, Netcode for Entities, Mirror, Fish-Net, Photon | `MultiplayerAPI`, `MultiplayerSynchronizer` | built-in replication |

Web games: Phaser, PixiJS, Kaplay, Three.js/Babylon.js; `requestAnimationFrame` loop with fixed-timestep accumulator (see Gaffer); Rapier or Matter.js for physics.

---

# PART C. Notes for pack authors and the router

## C1. Router triggers (starting lists)
- **web-design**: premium, clean, modern, sleek, landing page, hero, animation, animate, transition, morph, hover, scroll, parallax, smooth, snappy, bouncy, spring, glassy, gradient, dark mode, font, typography, spacing, layout, responsive, card, button, modal, skeleton, loading, Tailwind, shadcn, Framer Motion, Motion, GSAP, Lenis, Three.js, "looks like", Apple-like, Linear-like, Awwwards.
- **game-dev**: jump, floaty, coyote, dash, hit, juicy, game feel, camera, shake, enemy, boss, combat, dodge, parry, hitbox, i-frames, AI, pathfinding, spawn, loot, XP, level design, roguelike, metroidvania, soulslike, multiplayer, rollback, lag, FPS, pooling, Unity, Godot, Unreal, GDScript, C#, Phaser.
- Target app hints: Cursor/Claude Code/Codex in a repo with `package.json` containing `framer-motion`/`motion`/`gsap`/`tailwindcss` -> web-design; `ProjectSettings/ProjectVersion.txt` (Unity), `project.godot` (Godot), `*.uproject` (Unreal) -> game-dev, and these files also give the engine version for free. [M]

## C2. Budget and shape
- Each pack should ship the full dictionary as retrievable rows but inject only the top matches (8-15 rows) plus the skeleton and the anti-slop block into the system prompt. A whole 100-row table is roughly 8-10k tokens, which would hurt the ~0.6s target.
- The "terms added" flash (+ coyote time, + jump buffer) comes straight from the "Precise terms" column: keep those cells short and canonical so string matching works.
- Keep the "Assumed:" line pattern: one line, last in the prompt.

## C3. What is unverified or version-dependent (re-check before shipping a pack)
- M3 easing name-to-value mapping: values read from material-web tokens [V]; which value belongs to which token name is from memory.
- Apple "liquid glass" CSS approximation, `interpolate-size` support, React `<ViewTransition>`, Firefox cross-document view transitions, NumberFlow, iOS haptics on web: `[?]`.
- Adam Wathan / `bg-indigo-500` as the cause of purple AI UIs: only secondary sources, causal claim unproven.
- Hit-stop frame counts, parry windows, i-frame counts, telegraph times, spring parameter recommendations: practitioner rules of thumb `[M]`, not from one citable source. Dark Souls i-frame counts differ per version and weight; no number given on purpose.
- Eiserloh's trauma-based shake (GDC 2016 "Juicing Your Cameras With Math") and Valve's lag-compensation docs were not opened this session (Valve wiki sits behind a bot check).
- Codrops and Awwwards vocabulary was taken from general knowledge plus the Awwwards collection URL; Codrops pages blocked CLI access.
- Engine docs versions seen: Unity 6000.7 manual, UE 5.9 docs, Cinemachine 3.1.x, Godot stable 4.x. Engine API names in B6 are from memory except where marked [V].
