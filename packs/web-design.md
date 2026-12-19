---
id: web-design
kind: domain
name: Web, UI and motion design
triggers: [hero, landing page, landing, homepage, website, navbar, navigation bar, header, footer, section, button, buttons, card, cards, modal, layout, spacing, padding, font, fonts, typography, colors, palette, gradient, animation, animations, animate, transition, transitions, hover, scroll, scrolling, parallax, responsive, mobile, phone, premium, cheap, sleek, modern, aesthetic, ui, ux, web, webpage, html, css!, tailwind!, shadcn!, framer!, framer-motion!, gsap!, lenis!, "dark mode", "looks cheap", "looks ugly", "looks bad", "looks off", "make it pop", "pricing page", "landing page", "too plain", "looks boring", "like linear", "like stripe", "like apple", "feels janky"]
apps: [figma.com, com.figma.desktop, framer.com, webflow.com]
---
# Web, UI and motion design

## Vibe dictionary
- "premium" / "looks cheap" / "expensive" -> restraint (fewer elements), generous whitespace, tight display tracking, restrained palette, hairline borders
- "make it pop" -> one saturated accent on the primary CTA and active state only, higher contrast, everything else neutral
- "like linear" -> near-black surfaces, hairline borders (white at 6-10%), soft radial glow behind the hero, 13-14px UI text, fast motion (150-250ms)
- "like stripe" -> same-hue mesh gradient, layered soft shadows, tabular numerals, real product UI as visuals
- "like apple" -> oversized display type, full-bleed product imagery, scroll-pinned storytelling (pin + scrub), translucent blur nav
- "like vercel" -> monochrome ramp, Geist Sans and Geist Mono, dot-grid background, tiny uppercase labels
- "clean" -> consistent spacing scale, one alignment axis, comfortable text measure, one radius family
- "minimal" -> fewer elements, one typeface, no decoration, every element carries information or an action
- "modern" -> commit to one named idiom (Linear-dark, Stripe-gradient, bento grid, editorial)
- "techy" / "futuristic" -> near-black base, monospace labels, dot or line grid (4-8% opacity), one neon accent for state and CTAs only
- "playful" / "fun" / "cute" -> large radius (20-32px), 3-4 saturated hues, rounded display face, springy motion (bounce 0.3-0.5)
- "brutalist" -> 2-4px solid borders, hard offset shadows (4px 4px 0, no blur), flat saturated blocks
- "editorial" / "magazine" -> serif display face, 18-20px body at 1.6 line-height, asymmetric 12-column grid, pull quotes
- "luxury" / "elegant" -> high-contrast serif, wide-tracked caps (+0.15em), black and cream palette, slow fades (600-900ms)
- "bold" / "loud" -> fluid display type with clamp(), weight 800-900, line-height 0.9-1.0, high-contrast color blocks
- "glassy" / "frosted" -> backdrop-filter blur (16-24px), translucent fill (8-20%), 1px inner border, contrast check
- "bento" -> CSS grid with mixed spans, uniform gap (12-16px), one idea per cell
- "dark mode" -> near-black base (not pure black), elevation by lighter surfaces, desaturated accents, prefers-color-scheme
- "font looks generic" / "boring font" -> distinctive display face paired with a text face, no Inter/Roboto/Arial default, font-display swap
- "text too small" / "hard to read" -> body 16-18px, line-height 1.5-1.7, 60-75ch measure, contrast 4.5:1
- "headline needs punch" -> type scale (ratio 1.25-1.333), weight 600-800, line-height 1.0-1.1, text-wrap balance
- "everything looks the same" / "hierarchy is flat" -> three emphasis levels max, eyebrow label, muted secondary text
- "colors feel off" -> tokenized palette (neutral ramp plus one brand ramp in oklch), 60-30-10 split, semantic color tokens
- "gradient looks cheap" -> same-hue gradient (hue shift under 30 deg), subtle noise overlay (3-6%), no purple-to-pink default
- "spacing feels off" / "cramped" -> spacing scale, proximity (inner gaps smaller than outer gaps), consistent section rhythm
- "cluttered" / "too busy" -> one primary action per view, spacing instead of borders, progressive disclosure
- "buttons all over the place" / "misaligned" -> button hierarchy (one primary, one secondary), shared height and radius, alignment to one grid
- "hero is weak" / "hero looks bad" -> outcome-first headline, short subhead (under 20 words), primary plus secondary CTA, real product visual
- "looks bad on phone" / "broken on mobile" -> mobile-first breakpoints (360/768/1024), no horizontal overflow, fluid type with clamp(), touch targets 44px, dvh instead of vh
- "table goes off the screen" -> horizontal scroll container or stacked card rows on small screens, sticky first column
- "flat" / "needs depth" -> layered shadows tinted to the surface, 1px top highlight, subtle grain (3-8%)
- "smooth" -> transform and opacity only, ease-out or spring easing (never linear for UI), no animating width/height/top/left
- "janky" / "jumps in weird" / "laggy animation" -> compositor-only properties, layout shift (reserve space), layout thrash, DevTools Performance profile
- "snappy" -> short durations (120-200ms), ease-out cubic-bezier(0.2,0,0,1), no entry delay, no overshoot
- "bouncy" / "springy" -> spring physics (Motion bounce 0.3-0.5), overshoot under 10%
- "fade in on scroll" / "reveal on scroll" / "animate in" -> scroll-triggered reveal (translateY 16-24px plus opacity, 500-700ms, once at 20-30% visible), above-the-fold content static
- "one after another" / "cascade" -> stagger (40-80ms per item, total under 600ms)
- "hover feels dead" -> hover transition (150-200ms on transform, shadow, color), @media (hover: hover), matching :focus-visible style
- "button feels good" / "satisfying click" -> press feedback (:active scale 0.96-0.98), spring return, inline spinner without width jump
- "morph into" / "expands into" -> shared-element transition (View Transitions API or Motion layoutId), FLIP
- "smooth scrolling" / "buttery scroll" -> Lenis smooth scroll (lerp 0.1), disabled under reduced motion
- "parallax" -> transform-only layers at different rates (10-30%), off under reduced motion
- "loading feels slow" -> skeleton matching the final layout, optimistic UI, reserved space to avoid CLS
- "accessible" -> semantic HTML, visible focus, contrast 4.5:1, prefers-reduced-motion fallback

## Prompt skeleton
A creative brief in plain prose, 1-4 sentences:
- What to change (page, section or component) and the feel, in a few exact direction words resolved from the vibe words.
- The reference the user named, translated into its real traits.
- The one moment that should stand out, if the user implied one (a hero reveal, a page transition, a scroll scene). Motion that answers an action is welcome; scattered entrance effects are not.
- 2-4 named patterns to avoid that fit this request (see Anti-slop), and what stays: stack, content, copy, palette.
- For a wide-open look: ask for 2-3 distinct directions before building. Ask the agent to check a screenshot before it says it's done.

## Anti-slop
Named defaults current models fall into. Pick the 2-4 that fit the request and name them; never paste the whole list:
- purple or blue-violet gradients; glow blobs; gradient text
- the SaaS card kit: identical rounded cards, one radius everywhere, the same soft grey shadow under each
- a tracked ALL-CAPS eyebrow label over every heading; one italic or colored accent word in the headline
- numbered 01 / 02 / 03 section markers when the content is not a sequence
- fade-and-slide-up on every section; hover lift on every card
- cream background with a serif display and a terracotta accent; near-black with one acid-green accent
- emoji or generic line icons as decoration; "→" appended to every link
Restyle, don't redesign: no new sections, pages, copy or components the user did not ask for. Fonts, hex values and sizes only if the user or project gave them.

## Examples
### Flat pricing cards
Said: the pricing cards look flat and kinda boring
Prompt: The pricing cards look flat. Give them real depth and a clear hierarchy so the recommended plan is the obvious choice, without touching their content or layout. Avoid the generic card kit: not the same soft grey shadow and radius on every card, no gradient washes. Check a screenshot before you call it done.

### Dead button
Said: the buttons feel dead when you click them
Prompt: The buttons feel dead when pressed. Give them tactile press feedback (a quick press-down with a spring return) and matching hover and focus states. Change only the button states.

### Premium like Linear
Said: ok so the landing page looks cheap, make it feel premium like linear or something
Prompt: My landing page looks cheap. Make it feel premium the way Linear does: dark and dense, precise type, hairline structure instead of boxes, fast and quiet motion. Keep the content and sections. Avoid purple gradients, glow blobs and an ALL-CAPS eyebrow over every heading.
