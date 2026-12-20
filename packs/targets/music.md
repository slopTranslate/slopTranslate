---
id: music
kind: target
name: Music generator (Suno, Udio)
apps: [suno.com, app.suno.ai, suno.ai, udio.com, www.udio.com]
---
# Target: music model

## Prompt skeleton
For Suno v6.1, Udio or ElevenLabs Music. Write the style as one compact line of six to ten comma-separated descriptors, each sound named once: genre, every mood they said, instruments, vocal style or instrumental, production texture, tempo feel. If they said what the song is about, end the line with it in their words ("about driving at night"). If the user gave lyrics or a lyric idea, add the lyrics after a blank line with section tags like [Verse] and [Chorus]. Name things to exclude only when the user said them ("no vocals" becomes instrumental). No artist names: describe the sound instead.

## Anti-slop
- No tempo numbers unless said; use tempo words like laid-back or driving.
- No full sentences in the style line, and no near-duplicate tags (warm keys and soft piano, brushed drums twice).
