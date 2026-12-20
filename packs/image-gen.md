---
id: image-gen
kind: domain
name: Image generation
triggers: [image, images, picture, pictures, photo, photos, illustration, drawing, render, wallpaper, poster, logo, thumbnail, sticker, icon, portrait, headshot, midjourney!, ideogram!, flux!, dall-e!, "nano banana", "product shot", "product photo", "make me a picture", "generate an image", "make an image", "draw me", "profile picture", "album cover", "youtube thumbnail", "instagram post"]
apps: [midjourney.com, ideogram.ai, leonardo.ai, krea.ai, firefly.adobe.com, labs.google/fx/tools/whisk, labs.google/fx/tools/image-fx, recraft.ai, playground.bfl.ai]
---
# Image generation

## Vibe dictionary
- "cozy" / "warm" -> warm practical lights, soft shadows, close framing, textured materials
- "moody" / "dark" -> low-key light, deep shadows, one motivated light source, muted palette
- "cinematic" [portrait, person, man, woman, character] -> shallow depth of field, rim light, a film still framing, a story in the expression
- "cinematic" [city, street, landscape, building, tokyo, night] -> wide establishing frame, atmospheric haze, practical lights, anamorphic feel
- "cinematic" [default] -> film still framing, motivated light, a clear mood
- "premium" / "high end" [product, bottle, watch, shoe, phone, perfume, packaging] -> studio product shot, controlled reflections, seamless backdrop, crisp edge light
- "premium" / "high end" [default] -> restrained palette, careful composition, refined materials
- "epic" / "huge" -> low angle, tiny figure against a vast scene, dramatic sky, depth through haze
- "dreamy" / "soft" -> soft focus, pastel light, bloom, gentle haze
- "realistic" / "like a photo" -> photographic, natural light, a real lens look, imperfect detail
- "anime" / "cartoon" / "illustrated" -> name the medium: cel-shaded anime, flat vector, painterly gouache, ink linework
- "retro" / "vintage" -> film grain, period palette, period lens and lighting
- "clean" / "minimal" -> negative space, one subject, simple backdrop, limited palette
- "vibrant" / "colorful" -> saturated complementary colors, bright even light
- "wallpaper" / "desktop wallpaper" -> wide frame, subject off center, calm areas for icons
- "phone wallpaper" / "story" -> tall frame, subject in the middle third
- "logo" / "icon" -> simple flat mark, limited colors, works small, plain background
- "thumbnail" -> one bold subject, high contrast, readable at a glance, space for text if asked

## Prompt skeleton
One visual paragraph: the subject, the setting, the light, the mood, the composition and the medium. Turn vague vibe words into what the camera would see. Keep every detail the user gave and invent no extra props, people or text.

## Anti-slop
- teal and orange grading by default
- glossy plastic skin, symmetrical centered faces
- quality spam like "8k masterpiece"

## Examples
### Cozy cafe wallpaper
Said: like a little bookstore at dusk, snowy, kinda nostalgic, for my phone background
Prompt: A small bookstore at dusk in falling snow, warm window light spilling onto the sidewalk, soft nostalgic film grain, tall frame with the shop in the middle third --ar 9:16

### Product shot
Said: make my perfume bottle look expensive
Prompt: A perfume bottle as a high-end studio product shot, controlled reflections on the glass, seamless dark backdrop, a crisp edge light tracing the silhouette.
