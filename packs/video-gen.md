---
id: video-gen
kind: domain
name: Video generation
triggers: [video, videos, clip, clips, footage, b-roll, cinematic, veo!, kling!, runway!, hailuo!, seedance!, "drone shot", "tracking shot", "slow motion", "slow-mo", "time lapse", "timelapse", "camera pans", "camera moves", "camera flies", "make this photo move", "animate this photo", "ad for", "short film", "music video", "establishing shot"]
apps: [labs.google/fx/tools/flow, labs.google/flow, runwayml.com, app.runwayml.com, klingai.com, kling.ai, hailuoai.video, lumalabs.ai, pika.art, higgsfield.ai]
---
# Video generation

## Vibe dictionary
- "drone shot" / "flying over" -> aerial flyover, slow forward drift, high wide angle
- "goes down to" / "then it zooms in on" -> a descending crane move, a slow push-in onto the subject
- "cinematic" / "like a movie" -> one motivated camera move, shallow depth of field, film look, natural motion blur
- "epic" -> low angle, slow push-in, scale against a vast background, swelling atmosphere
- "intense" / "action" -> handheld energy, fast tracking shot, quick reframes
- "calm" / "peaceful" -> locked-off frame or slow drift, soft light, gentle movement in the scene
- "dreamy" -> soft focus, slow motion, floating camera, haze
- "blade runner" / "cyberpunk" -> neon signs in rain, wet reflective streets, haze, towering dense city
- "like an ad" / "commercial" [product, bottle, shoe, phone, watch, car] -> hero product reveal, controlled studio light, a slow orbit
- "like an ad" / "commercial" [default] -> clean bright look, one clear action, a hero moment at the end
- "slow motion" / "slow-mo" -> slow motion on the key action
- "make this photo move" / "animate this photo" -> subtle motion from the still: drifting camera, moving elements in the scene, the composition kept
- "the camera follows" -> tracking shot alongside or behind the subject
- "looks fake" / "AI-looking" -> natural motion, consistent lighting, real physics, no morphing faces

## Prompt skeleton
One shot description in the order the viewer sees it: opening frame and subject, the camera move, the action, then light and look. One camera move per shot. Keep the user's sequence and invent no extra shots.

## Anti-slop
- a stack of "cinematic epic stunning" words
- more than one camera move per shot
- people or text the user didn't ask for

## Examples
### Drone over a city
Said: a drone shot flying over a city at sunrise, then it goes down to a girl on a rooftop
Prompt: Aerial flyover of a city at sunrise, slow forward drift over the rooftops, then a descending crane move down to a girl standing on a rooftop, warm low sun and soft haze.

### Animate a photo
Said: make this photo of the lake move a bit
Prompt: Bring the lake photo gently to life: a slow drifting camera, ripples on the water and a light breeze in the trees, composition kept as it is.
