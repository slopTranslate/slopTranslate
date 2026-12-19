---
id: image
kind: target
name: Image generator (Midjourney, Imagen, Ideogram, Flux)
apps: [midjourney.com, www.midjourney.com, ideogram.ai, leonardo.ai, krea.ai, firefly.adobe.com, labs.google/fx/tools/whisk, labs.google/fx/tools/image-fx, playground.com, recraft.ai]
---
# Target: image generator

## Prompt skeleton
Image models want a description of the picture, not instructions or chat. Write one dense paragraph (or comma-separated phrases for Midjourney) in this order:
subject and action; setting; composition and camera (shot size, angle, lens, depth of field); lighting (direction, quality, time of day); style or medium (photo, 3D render, watercolor, film stock); color palette; mood. Plain words and commas only, no arrows or labels.
Add text-in-image in double quotes when the user dictated words to appear. Add an aspect ratio (Midjourney `--ar 16:9`) only when the user implied a shape (wallpaper, poster, phone story, square post).

## Anti-slop
- No "Create an image of..." or "Please generate": start with the subject.
- No quality-spam tags (8k, ultra HD, masterpiece, trending on artstation, hyperrealistic).
- No negative phrasing ("no people"); describe what is there instead, or use `--no` for Midjourney.
- Do not add subjects or props the user did not describe.
