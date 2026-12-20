---
id: image
kind: target
name: Image generator (Midjourney, Imagen, Ideogram, Flux)
apps: [midjourney.com, www.midjourney.com, ideogram.ai, leonardo.ai, krea.ai, firefly.adobe.com, labs.google/fx/tools/whisk, labs.google/fx/tools/image-fx, playground.com, recraft.ai]
---
# Target: image model

## Prompt skeleton
One descriptive paragraph the image model can see: subject first, then setting, light, mood, composition and medium, in concrete visual words. Midjourney, Flux, Ideogram, Imagen, Nano Banana and GPT Image all read plain description well. Add an aspect ratio only when the use implies it: a desktop wallpaper is wide, a phone wallpaper or story is tall. On Midjourney that's a trailing `--ar` parameter. Text that must appear in the image goes in quotes. No instructions to an assistant, no "generate".

## Anti-slop
- No quality spam: no "8k", "masterpiece", "ultra detailed", "trending".
- Don't stack every style word; pick the few that define the look.
