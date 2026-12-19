---
id: video-gen
kind: domain
name: Video generation
triggers: [video, videos, clip, clips, footage, b-roll, cinematic, veo!, kling!, runway!, hailuo!, seedance!, "drone shot", "tracking shot", "slow motion", "slow-mo", "time lapse", "timelapse", "camera pans", "camera moves", "camera flies", "make this photo move", "animate this photo", "ad for", "short film", "music video", "establishing shot"]
apps: [labs.google/fx/tools/flow, labs.google/flow, runwayml.com, app.runwayml.com, klingai.com, kling.ai, hailuoai.video, lumalabs.ai, pika.art, higgsfield.ai]
---
# Video generation

## Vibe dictionary
- "cinematic" -> anamorphic look, shallow depth of field, slow dolly-in, motivated lighting, subtle film grain, held composition
- "drone shot" / "flying over" -> aerial flyover, steady forward glide, slow descent or rise, wide lens
- "fpv" -> fast FPV drone dive and bank, wide lens, speed ramps
- "epic reveal" -> crane up from a low foreground to a wide vista, subject small against scale
- "dramatic" -> slow push-in, low-key light, held beat before the action
- "tense" / "suspense" -> slow creeping dolly-in, slight Dutch angle, deep shadows, low drone and silence
- "smooth" -> gimbal glide at constant slow speed, no jitter
- "handheld" / "raw" -> handheld micro-shake, imperfect framing, available light, quick reframes
- "documentary" -> handheld long lens, natural light, off-center interview framing
- "tiktok style" / "ugc" -> vertical 9:16, selfie POV, arm's-length phone framing, direct-to-camera speech
- "fast" / "energetic" -> 0.5-1 s shots, whip pans, crash zooms, speed ramps, cuts on the beat
- "slow" / "calm" -> locked-off or very slow dolly, long take, ambient sound only
- "slow motion" -> 120 fps high-speed look, particles hanging in the air, sound stretched or muted
- "time lapse" -> fixed camera, clouds and shadows sweeping, day-to-night shift
- "orbit" / "spin around" -> arc shot circling the subject at a constant radius, subject centered
- "follow" / "chase" -> tracking shot behind the subject at shoulder height, matching pace
- "zoom into" / "goes down to" -> continuous descending move or push-in ending on the subject, one unbroken shot
- "vertigo" -> dolly zoom, background stretches, subject size constant
- "pov" -> first-person view, hands in frame, natural head bob
- "product shot" -> macro slider along the surface, turntable rotation, highlight rolling across an edge
- "hero shot" -> low angle, slow push-in, rim light, subject filling 60% of frame
- "emotional" -> close-up, slow push-in, soft backlight, held beat, quiet room tone
- "horror" -> low-key, long static takes, flickering practical, barely visible figure, ambient drone
- "action" -> handheld tracking, whip pans, motion blur, short shots, impact sound effects
- "noir" -> hard side light, venetian-blind shadows, smoke, desaturated
- "blade runner vibe" / "cyberpunk" -> neon signage in rain, volumetric haze, cool cyan with magenta accents, wet reflective streets
- "vintage film" -> 16mm grain, halation, gate weave, faded color
- "vhs" / "found footage" -> camcorder look, timestamp overlay, tracking noise, auto-focus hunting
- "anime" -> 2D hand-drawn animation, painted backgrounds, speed lines
- "realistic" -> live-action photoreal, natural physics, believable weight
- "less ai looking" / "wobbly" -> one subject, one action, one camera move, shorter shot, steady natural motion
- "natural movement" -> smaller, slower motion with weight and inertia, blinks and breathing
- "consistent character" -> identical character description every shot, reference images by role (Veo ingredients, Kling elements)
- "with sound" / "add audio" -> separate audio lines: SFX for on-screen events, ambient noise layer, dialogue in quotes with speaker and tone
- "loop" -> last frame matches the first, ambient motion only, static camera
- "one take" / "no cuts" -> continuous, seamless shot
- "vertical" / "for reels" -> 9:16, subject in the center safe zone
- "make this photo move" -> image-to-video: describe only the motion and camera, not the image content

## Prompt skeleton
- Per shot: shot size and lens, camera move, subject with 2-3 identifying details doing one visible action, setting and time, light source, style, then audio on its own lines.
- Several moments become numbered shots or timestamps ([00:00-00:04]), each with one camera move.
- Duration and aspect ratio only if the user gave them or the platform implies them.

## Anti-slop
- One camera move and one action per shot; no added characters, dialogue, cuts or music the user did not describe.
- Name the move, lens and light instead of "epic, stunning, cinematic" alone.
- Dialogue verbatim in quotes; list unwanted elements as nouns, not "no ...".

## Examples
### Rainy walk
Said: cinematic shot of a guy walking in the rain, with sound
Prompt: Slow tracking shot from behind at shoulder height, 35mm lens, shallow depth of field: a man in a dark wool coat walks along a wet empty street at night, collar up, hands in pockets. Sodium streetlamps reflect on the asphalt as light rain streaks through the beams. Muted blue-green grade, subtle film grain.
SFX: steady rain on pavement, footsteps with a slight splash.
Ambient noise: distant traffic.

### Photo to motion
Said: make this photo move, make it epic
Prompt: The camera slowly pushes in as the woman turns her head toward the distant mountains. Wind moves her hair and the long grass. Continuous, seamless shot.
