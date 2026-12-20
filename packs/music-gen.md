---
id: music-gen
kind: domain
name: Music generation
triggers: [song, songs, music, beat, beats, track, lofi, lo-fi, lyrics, chorus, verse, bpm!, instrumental, vocals, singer, rap, melody, tempo, genre, suno!, udio!, edm!, synthwave!, trap, drill, house, techno, "no vocals", "background music", "theme song", "make a song", "make a beat", "sad song", "love song", "diss track"]
apps: [suno.com, suno.ai, app.suno.ai, udio.com, elevenlabs.io/app/music]
---
# Music generation

## Vibe dictionary
- "chill" / "lofi" / "for studying" -> lo-fi hip hop, laid-back swung drums, warm keys, vinyl crackle, mellow bass
- "sad" / "melancholy" -> minor key, sparse arrangement, soft piano or strings, intimate vocal
- "cozy" -> warm tape saturation, soft keys, gentle brushed drums, room ambience
- "hype" / "gym" / "energetic" -> driving drums, punchy bass, big build and drop, chant hooks
- "epic" / "cinematic" -> orchestral swells, big percussion, choir pads, a rising build
- "dark" / "aggressive" -> distorted bass, heavy drums, minor key, gritty texture
- "happy" / "upbeat" -> major key, bright synths or guitars, bouncy groove, handclaps
- "dreamy" / "ethereal" -> reverb-drenched guitars, airy vocals, shimmering pads
- "80s" / "retro" / "synthwave" -> analog synths, gated reverb drums, arpeggiated bass
- "punchy" / "hits hard" -> tight compressed drums, sidechain pumping, a heavy low end
- "rain sounds" / "ambience" -> rain ambience layered under the track
- "no vocals" / "instrumental" -> instrumental
- "like <artist>" -> describe that artist's sound: genre, era, instruments, vocal style; no names
- "catchy" -> a simple repeated hook, a clear chorus, a memorable melody
- "slow" / "fast" -> laid-back, mid-tempo, driving or frantic tempo feel

## Prompt skeleton
A compact style line of comma-separated descriptors: genre, mood, instruments, vocals or instrumental, texture, tempo feel. Add lyrics with section tags only when the user gave lyrics or a lyric idea. Keep every exclusion the user said.

## Anti-slop
- artist names in the style line
- tempo numbers the user didn't say
- full sentences instead of descriptors

## Examples
### Late-night coding beat
Said: something chill for coding at night, kinda jazzy, no singing
Prompt: jazzy lo-fi hip hop, late-night and calm, soft Rhodes chords, brushed swung drums, upright bass, vinyl crackle, instrumental

### Gym track
Said: something hype for the gym, like really hard
Prompt: hard-hitting trap, aggressive and energetic, distorted 808s, tight punchy drums, sidechain pumping, chant hooks, driving tempo
