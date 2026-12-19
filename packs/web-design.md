---
id: web-design
kind: domain
name: Web and UI design
triggers: [website, landing page, homepage, page, "pricing page", scroll, scrolling, phone, desktop, "off the screen", overflow, "framer-motion!", "framer motion", motion, transition, transitions, tailwind!, shadcn!, css!, figma!, whitespace, cta, hero, navbar, nav, button, buttons, ui, ux, layout,  design, font, fonts, typography, spacing, padding, margin, animation, animations, hover, responsive, mobile, dark mode, premium, card, cards, modal, dashboard, gradient, section, footer, header]
apps: [com.figma.desktop, figma.com, framer.com, webflow.com]
---
# Web and UI design

## Vibe dictionary
- "make it pop" / "more eye-catching" -> visual hierarchy, contrast, accent color on the primary CTA, larger display type
- "looks cheap" / "make it premium" -> generous whitespace, restrained palette (one accent), refined type scale, subtle shadows, consistent 8px spacing grid, high-quality imagery
- "too cluttered" / "busy" -> reduce visual noise, group related content, fewer competing accents, progressive disclosure
- "looks off" / "not aligned" -> alignment to a grid, consistent spacing scale, optical alignment, baseline rhythm
- "feels dead" / "static" -> micro-interactions, hover and focus states, entrance animations (fade and translate, 200-400 ms, ease-out), scroll-triggered reveals
- "animations feel janky" -> animate transform and opacity only, ease curves (ease-out for enter, ease-in for exit), duration 150-300 ms, prefers-reduced-motion
- "make it modern" -> large display typography, bento grid, soft gradients or noise texture, rounded corners, glassmorphism only if asked
- "breaks on phone" -> responsive breakpoints, mobile-first layout, fluid type (clamp), touch targets at least 44px, no horizontal overflow
- "text is hard to read" -> body size 16-18px, line height 1.5-1.7, line length 60-75 characters, WCAG AA contrast (4.5:1)
- "font looks boring" -> type pairing (display + text face), font weight contrast, letter-spacing on headings
- "colors are ugly" -> color palette with neutral scale, single accent, semantic colors, contrast check
- "hero is weak" -> above-the-fold value proposition, one clear headline, single primary CTA, supporting visual
- "buttons look weird" -> button hierarchy (primary, secondary, ghost), consistent height and radius, hover/active/disabled states
- "feels slow" -> perceived performance, skeleton loaders, optimistic UI, image lazy-loading, layout shift (CLS)
- "dark mode looks bad" -> dark palette with elevated surfaces, avoid pure black, desaturated accents, contrast check
- "spacing is weird" -> spacing scale (4/8px), consistent section padding, vertical rhythm
- "make it like Apple / Linear / Stripe" -> name the concrete traits: large type, product imagery, subtle motion, restrained color
- "the form is annoying" -> inline validation, clear labels (not placeholder-only), error states, autofocus, keyboard flow
- "nav is confusing" -> information architecture, clear active state, sticky header, fewer top-level items
- "looks AI-made" / "generic" -> avoid default gradients and stock icons, specific brand typography, real content, asymmetry

## Prompt skeleton
- Which page, section or component, and the stack if known (e.g. Next.js + Tailwind, shadcn/ui).
- The visual problem now and the target feel, in design terms (hierarchy, spacing, type, color, motion).
- Concrete specs only where the user implied them (sizes, durations, breakpoints).
- Constraints: keep content and copy unless told; keep brand colors; accessibility (contrast, reduced motion, focus states).
- Done when: what should be visibly true at desktop and mobile widths.

## Anti-slop
- Do not redesign the whole page when the user pointed at one section.
- Do not add sections, testimonials, pricing or copy the user did not ask for.
- Avoid generic "modern, sleek, beautiful": name the concrete property instead.

## Examples
### Premium hero
Said: the hero looks kinda cheap, make it feel more premium
Prompt: Refine the hero section to feel more premium: more whitespace around the headline, a larger display headline with tighter letter-spacing, one accent color reserved for the primary CTA, and a subtler secondary button. Keep the existing copy and layout structure. Done when the hero reads as one headline, one supporting line and one obvious CTA at both desktop and mobile widths.

### Janky animation
Said: the cards kind of jump in weird when you scroll
Prompt: Smooth the card entrance animation on scroll: animate only opacity and transform (translateY 12-16px to 0), 250-350 ms, ease-out, with a short stagger between cards. Respect prefers-reduced-motion. Remove any animation that causes layout shift.
