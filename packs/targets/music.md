---
id: music
kind: target
name: Music generator (Suno, Udio)
apps: [suno.com, app.suno.ai, suno.ai, udio.com, www.udio.com]
---
# Target: music generator

## Prompt skeleton
Write the style prompt as one line of comma-separated tags (commas only, no arrows), covering in this order: genre and subgenre; era or reference scene, only if implied; tempo (BPM); key instruments and production (e.g. analog synths, 808s, live drums, tape saturation); vocal type and delivery (female breathy alto, male gritty baritone, instrumental); mood and energy arc. Skip any slot the user gave nothing for (never leave an empty tag or a double comma); fill a slot with a genre-typical value only when the genre clearly implies it (lo-fi hip hop -> 70-90 BPM, dusty drums, vinyl crackle).
If the user dictated lyrics, output them after a blank line with structure tags: [Verse], [Pre-Chorus], [Chorus], [Bridge], [Outro]. Keep their lyrics verbatim; do not write new lyrics unless asked.

## Anti-slop
- Do not name real artists; describe their sound instead (Suno rejects artist names).
- No sentences like "Make a song that...": tags only for the style.
- Do not add a genre or instrument the user did not imply.
