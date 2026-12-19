---
id: image-gen
kind: domain
name: Image generation
triggers: [image, images, picture, pictures, photo, photos, illustration, drawing, render, wallpaper, poster, logo, thumbnail, sticker, icon, portrait, headshot, midjourney!, ideogram!, flux!, dall-e!, "nano banana", "product shot", "product photo", "make me a picture", "generate an image", "make an image", "draw me", "profile picture", "album cover", "youtube thumbnail", "instagram post"]
apps: [midjourney.com, ideogram.ai, leonardo.ai, krea.ai, firefly.adobe.com, labs.google/fx/tools/whisk, labs.google/fx/tools/image-fx, recraft.ai, playground.bfl.ai]
---
# Image generation

## Vibe dictionary
- "cinematic" -> widescreen frame (2.39:1), anamorphic lens, shallow depth of field, motivated practical light, film grain (Cinestill 800T or Kodak Vision3 look), subject off-center
- "realistic" / "looks real" -> unretouched photograph, named camera and lens, available light, visible skin texture, candid not posed, ordinary location
- "less ai looking" -> asymmetry, uneven light, mundane setting, off-center candid framing, specific wear and dirt; in Midjourney --raw and lower --s
- "professional product shot" / "clean product shot" -> seamless sweep or matte surface, large softbox key plus strip-light rim, controlled reflections, 100mm macro at f/8, negative space for copy
- "moody" -> low-key lighting, single source, deep shadows, desaturated palette with one accent color, haze
- "dreamy" -> soft diffusion (Pro-Mist look), pastel high-key, backlit haze, bloom on highlights
- "cozy" -> warm 2700K practical lamps, knit textures, steam from a mug, rain on the window, amber palette, shallow depth of field
- "gritty" -> 35mm grain, crushed blacks, hard on-camera flash, off-level handheld framing
- "vintage" / "retro" -> name the era and medium (1970s Kodachrome, faded cyan dyes, light leaks, soft vignette)
- "minimal" / "clean" -> one subject, 60%+ negative space, flat even light, 2-3 color palette, seamless background
- "luxurious" -> dark marble, brushed brass, warm low-key light, specular highlights, restrained gold accent
- "epic" -> low angle, 16-24mm wide, tiny figure against towering scale, atmospheric perspective, dramatic sky
- "futuristic" / "sci-fi" -> brushed aluminum and frosted glass, volumetric light, cool cyan on charcoal
- "cute" -> rounded forms, large head-to-body ratio, pastel palette, soft vinyl-toy texture
- "japanese minimal" / "zen" -> wabi-sabi restraint, washi paper and pale wood textures, muted natural palette, generous negative space
- "pixar style" -> stylized 3D animated feature look, subsurface scattering, soft global illumination, rounded appealing shapes
- "anime" -> cel shading, hand-drawn key-frame look, painted background
- "watercolor" -> wet-on-wet bleeds, cold-press paper grain, unpainted paper as highlights
- "flat illustration" -> flat vector shapes, 4-color palette, uniform stroke weight, no gradients
- "isometric" -> 30-degree isometric projection, miniature diorama, clean edges
- "logo" -> simple flat vector mark, strong silhouette, 1-2 colors, centered on white, text only if quoted
- "dramatic lighting" -> single hard key at 45 degrees, chiaroscuro, Rembrandt triangle, dark background
- "soft lighting" -> large diffused source, overcast or close softbox, low contrast
- "neon" -> named colored sources per side (magenta camera-left, cyan right), wet reflections, haze
- "golden hour" -> low sun, warm rim light, long shadows
- "blue hour" -> deep blue ambient sky, warm windows glowing
- "blurry background" -> 85mm f/1.8, creamy bokeh, strong subject separation
- "sharp" -> f/8-f/11, deep focus, high micro-contrast
- "close-up" -> 85-135mm, eyes on the upper third, shallow focus
- "wide shot" / "establishing" -> 24mm, subject small in frame, readable environment, layered depth
- "colorful" -> one named color scheme (complementary pair, 60/30/10), not rainbow
- "muted" -> desaturated earth tones, Kodak Portra 400 palette, soft highlights
- "black and white" -> monochrome, Tri-X 400 grain, strong tonal separation
- "film look" -> named stock (Portra 400, Ektar 100, Cinestill 800T, Tri-X 400)
- "wallpaper" / "desktop background" -> 16:9 (or 9:16 for phone), quiet center for icons, low detail where icons sit
- "youtube thumbnail" -> 16:9, one bold subject, exaggerated expression, high contrast, max 3-4 words
- "instagram post" -> 4:5 or 1:1, one clear focal subject, room for a caption crop
- "story" / "reel cover" -> 9:16, subject centered in the safe zone
- "poster" -> 2:3, title > subhead > details hierarchy, headline text in quotes
- "consistent character" -> fixed character description reused verbatim, reference images by role
- "fix the text" -> exact words in quotes, short strings, position and letter style, no other text
- "hyperdetailed" / "8k" -> drop quality spam; list the actual details (stitching, scratches, dust)

## Prompt skeleton
- Subject and action first, then setting, composition and lens, lighting with named sources, medium or film stock, palette, mood.
- Text that must appear goes in double quotes with its position.
- In a chat assistant (ChatGPT, Gemini): start with the use case ("Product photo for an Instagram post, 4:5"), then the scene in prose.
- Aspect ratio only when the use implies it (wallpaper, thumbnail, story, post, poster).

## Anti-slop
- No "8k, masterpiece, ultra detailed, trending": name concrete details instead.
- No new subjects, props or people the user did not describe; pick one style, don't stack three.
- Positive phrasing ("empty street", not "no cars"), except Midjourney --no.

## Examples
### Neon city
Said: a cool cyberpunk city at night, make it cinematic
Prompt: A lone courier in a yellow rain jacket crossing a wet side street at 2 a.m., steam from a ramen counter, hand-lettered shop signs, neon and sodium-vapor reflections on the asphalt, low angle from across the street on a 35mm lens, shallow depth of field, Cinestill 800T halation, fine grain, teal shadows with one magenta sign as the only saturated accent --ar 21:9 --raw

### Couch edit
Said: make the couch blue but don't change anything else
Prompt: Reupholster the sofa in deep cobalt blue velvet, keeping its seams and cushion shapes. Keep the room, lighting, rug, wall art and camera angle identical. Change nothing else.
