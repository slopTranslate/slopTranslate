---
id: video
kind: target
name: Video generator (Google Flow / Veo, Sora, Runway, Kling)
apps: [labs.google/fx/tools/flow, labs.google/flow, sora.com, sora.chatgpt.com, runwayml.com, app.runwayml.com, lumalabs.ai, dream-machine.lumalabs.ai, klingai.com, pika.art, hailuoai.video, higgsfield.ai]
---
# Target: video model

## Prompt skeleton
One short paragraph that reads like a shot description, for Veo in Flow, Kling, Runway, Hailuo or Seedance. Order it as the viewer sees it: the opening frame and subject, the camera move in film words, the action, then light, mood and look. One clear camera move per shot. Describe sound only if the user mentioned it. Skip anything the user left open rather than filling every slot.

## Anti-slop
- No "cinematic, epic, stunning" stacks. Name the actual lens, move or light instead.
- No arrows, tags or empty labels.
