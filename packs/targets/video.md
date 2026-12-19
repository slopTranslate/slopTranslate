---
id: video
kind: target
name: Video generator (Google Flow / Veo, Sora, Runway, Kling)
apps: [labs.google/fx/tools/flow, labs.google/flow, sora.com, sora.chatgpt.com, runwayml.com, app.runwayml.com, lumalabs.ai, dream-machine.lumalabs.ai, klingai.com, pika.art, hailuoai.video, higgsfield.ai]
---
# Target: video generator

## Prompt skeleton
Video models want one shot described like a director's shot note: two to four flowing sentences in present tense (no arrows, labels or bullet lists). Cover, in this order: shot type and lens; subject and the action over time (beginning to end); setting; camera movement (static, slow dolly-in, tracking, handheld, crane, orbit); lighting and time of day; style (cinematic, documentary, anime, film stock); audio when the model supports it (ambient sound, sound effects, dialogue in quotes with who says it); duration or pacing if the user gave it.
One shot per prompt; if the user described several, write them as numbered shots.

## Anti-slop
- No "Generate a video of...": start with the shot.
- No vague "cinematic, epic, stunning" alone: name the camera move, lens and light.
- Do not add characters, dialogue or cuts the user did not describe.
- Keep dialogue verbatim in quotes.
