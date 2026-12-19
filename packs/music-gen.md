---
id: music-gen
kind: domain
name: Music generation
triggers: [song, songs, music, beat, beats, track, lofi, lo-fi, lyrics, chorus, verse, bpm!, instrumental, vocals, singer, rap, melody, tempo, genre, suno!, udio!, edm!, synthwave!, trap, drill, house, techno, "no vocals", "background music", "theme song", "make a song", "make a beat", "sad song", "love song", "diss track"]
apps: [suno.com, suno.ai, app.suno.ai, udio.com, elevenlabs.io/app/music]
---
# Music generation

## Vibe dictionary
- "chill" -> 70-90 BPM, mellow Rhodes, soft brushed drums, tape saturation, laid-back swing
- "lofi" / "lo-fi" -> dusty swung drum break, tape wow and flutter, muffled highs, jazzy maj7 and min9 chords, 70-85 BPM, vinyl crackle
- "sad" / "heartbreak" -> minor key, 60-75 BPM, slow piano or acoustic guitar, breathy close vocal, long reverb tail
- "sad but cozy" / "bittersweet" -> minor-major mix, warm Rhodes, soft dynamics, gentle swing
- "happy" / "uplifting" -> major key, 115-128 BPM, bright acoustic strum, handclaps, sing-along chorus
- "hit harder" / "more punch" -> tight punchy kick, sidechained bass, parallel-compressed drums, silence before the drop
- "more energy" -> +10-20 BPM, four-on-the-floor kick, driving eighth-note bass, snare-roll build, bigger chorus lift
- "epic" / "cinematic" -> hybrid orchestral, low brass and taiko, string ostinato, risers, long build to a full climax
- "emotional" -> solo piano or cello, intimate close-mic'd vocal, slow build, sparse arrangement
- "dark" -> minor key, sub bass, detuned synths, sparse percussion, low drone
- "dreamy" -> shimmer reverb, chorus-washed guitars, wide pads, layered airy vocals
- "nostalgic" / "80s" -> gated-reverb snare, analog polysynth pads, chorus guitar, 100-120 BPM
- "warm" / "analog" -> tape saturation, tube compression, rounded highs
- "raw" / "live" -> room mics, one-take feel, slight timing looseness, amp hum
- "big chorus" -> stacked harmonies, gang vocals, drums lift in the pre-chorus
- "catchy" -> short repeated hook, call-and-response, hook in the first 15 seconds
- "groovy" -> swung sixteenths, syncopated bass, ghost notes, tight pocket
- "heavy" -> down-tuned palm-muted guitars, double kick, wall of sound
- "smooth vocals" -> breathy, intimate, close-mic'd, light vibrato
- "powerful vocals" -> belted chest voice, soaring, stacked harmonies
- "aggressive vocals" -> raspy, shouted, gritty belt
- "rap" -> tight flow, internal rhymes, ad-libs, dry vocal up front
- "trap" -> 130-145 BPM half-time, sliding 808s, rolling hi-hat triplets
- "drill" -> 140 BPM, sliding 808, sparse snare, eerie piano
- "boom bap" -> 85-95 BPM, dusty swung breakbeat, sampled keys, scratch hook
- "house" -> 122-126 BPM, four-on-the-floor, offbeat open hats, piano stabs
- "techno" -> 128-140 BPM, driving kick, hypnotic 16th-note sequence
- "drum and bass" -> 170-176 BPM, breakbeats, reese bass
- "synthwave" -> 100-120 BPM, arpeggiated polysynth, gated drums
- "ambient" -> no drums, evolving pads, field recordings, long reverb tails
- "phonk" -> cowbell melody, distorted 808, Memphis vocal chops, 130-160 BPM
- "afrobeats" -> 100-110 BPM, syncopated log drums and percussion, smooth melodic vocal
- "game music" -> loopable, motif in the first 4 bars, no hard ending
- "background music" / "for my video" -> instrumental, low dynamic range, sits under voice-over
- "rain sounds" -> rain ambience layer, field recording texture
- "no vocals" / "instrumental" -> instrumental, [Instrumental] tag, vocals in Exclude
- "like [artist]" -> describe the sound instead: era, vocal timbre, instruments, production, tempo
- "less generic" -> subgenre plus decade plus one specific instrument plus one recording condition
- "minimal" -> sparse arrangement, few elements, space between notes
- "lush" -> layered strings, wide pads, rich reverb, harmonies

## Prompt skeleton
- Style: 4-7 comma-separated descriptors, most important first: subgenre, tempo, 2-3 named instruments, vocal type and delivery, one production term, mood.
- Lyrics: the user's own words verbatim under section tags; otherwise a section skeleton with one-line placeholders like "(verse about missing her, concrete images)".
- Exclude: only what the user ruled out or what clashes with the style.

## Anti-slop
- No real artist names; describe their sound.
- No genre, instrument or vocal the user's words don't imply; no stacking 10+ descriptors.
- Don't write finished lyrics unless asked; placeholders describe what each section says.

## Examples
### Sad lo-fi with vocals
Said: sad lo-fi song about missing my ex, female voice
Prompt: Style: lo-fi bedroom pop, 72 BPM, warm Rhodes, muted nylon guitar, brushed drums, breathy close-mic'd female vocal, tape saturation, wistful

Lyrics:
[Intro: Rhodes only]
[Verse 1]
(missing my ex: small concrete details, two mugs, her side of the bed)
[Chorus]
(one short hook line about missing her, repeated)
[Verse 2]
[Chorus]
[Outro: fade out]

Exclude: autotune, heavy drops

### Trailer, no vocals
Said: epic trailer music, no vocals
Prompt: Style: cinematic hybrid orchestral trailer, 85 BPM building, low brass and taiko, string ostinato, risers, wide dynamics, tense then triumphant

Lyrics:
[Instrumental]
[Intro: low drone, sparse taiko]
[Build: string ostinato, risers]
[Drop: full orchestra and taiko]
[Outro: final hit, long ring-out]

Exclude: vocals
