# 03 - Generative media prompting (image, video, music, voice)

Research date: 2026-12-20. Input to the `image-gen`, `video-gen`, `music` packs and the image/video/music targets.
Evidence tags: **[official]** = fetched from the vendor's own docs/blog this session. **[3rd]** = third-party guide or news. **[unverified]** = could not confirm, or sources conflict. Everything marked [unverified] should be re-checked before it goes into a pack as a hard rule.

---

## 0. State of the tools (late Dec 2026) and what to target

The market moved a lot in 2026. Pack rules should name tool families, not only version numbers, because versions change monthly.

| Family | Current as of today | Notes |
|---|---|---|
| Midjourney | **V9** default since 2026-12-09 [3rd, several outlets; official release page not fetched]. V8.2 was default Jul-Dec, V8.1 Jun-Jul, V7 before. Niji 8 since 2026-11-24 [3rd]. | Official docs (docs.midjourney.com) returned HTTP 403 to my fetcher, so parameter facts below are from a third-party guide that tracks them: https://blakecrosley.com/en/guides/midjourney (updated 2026-12-14). Official reference to re-check: https://docs.midjourney.com/docs/parameter-list and https://docs.midjourney.com/docs/models |
| Google image | "Nano Banana" family: Nano Banana Pro = Gemini 3 Pro Image, Nano Banana 2 = Gemini 3.1 Flash Image [official search snippets]. The Google Cloud guide I fetched describes a newer model with 1K-8K output, thinking levels, layered SVG output (the page's summary called it "Nano Banana 3"; naming [unverified]). | https://cloud.google.com/blog/products/ai-machine-learning/ultimate-prompting-guide-for-nano-banana , https://deepmind.google/models/gemini-image/prompt-guide/ , https://blog.google/products/gemini/prompting-tips-nano-banana-pro/ |
| OpenAI image | `gpt-image-2.x` line; cookbook covers GPT-Image-2.6 (Flare, Sunburst variants) plus a 2.5 section [official]. Model naming is inconsistent across OpenAI pages [unverified]. | https://developers.openai.com/cookbook/examples/multimodal/image-gen-models-prompting-guide |
| Flux | FLUX.2 [pro] / [max] [official]. Newer variants may exist [unverified]. | https://docs.bfl.ai/guides/prompting_guide_flux2 |
| Ideogram | Docs cover 3.0, 4.0, 4.5, 4.6 [official]. | https://docs.ideogram.ai/using-ideogram/getting-started/prompting-guide/2-prompting-fundamentals |
| Veo / Flow | Veo 3.1 (audio, first/last frame, ingredients, timestamp multi-shot) [official]. Vertex guide now also names "Gemini Omni Flash" next to Veo [official, details unverified]. | https://cloud.google.com/blog/products/ai-machine-learning/ultimate-prompting-guide-for-veo-3-1 , https://docs.cloud.google.com/vertex-ai/generative-ai/docs/video/video-gen-prompt-guide , https://deepmind.google/models/veo/prompt-guide/ |
| Sora | **Being shut down.** OpenAI announced on 2026-03-24 it is closing the Sora app and API https://techcrunch.com/2026/03/24/openais-sora-was-the-creepiest-app-on-your-phone-now-its-shutting-down/ . Cookbook guide is archived https://developers.openai.com/cookbook/examples/sora/sora2_prompting_guide . Exact API end date [unverified]. | Do not build a Sora target. Keep its shot-block template as a generic pattern only. |
| Kling | Kling VIDEO 3.0 (multi-shot, Director Mode up to 6 shots, native audio, Omni/O3 references) [official blog]. Rumors of a 4.0 [unverified]. | https://kling.ai/blog/kling-ai-prompt-guide , https://kling.ai/blog/kling-video-3-director-mode-multi-shot-tutorial |
| Runway | Gen-4.5 is the flagship [3rd + official help center]. | https://academy.runwayml.com/prompt-guide , https://help.runwayml.com/hc/en-us/articles/48324313115155-Image-to-Video-Prompting-Guide |
| Hailuo (MiniMax) | Hailuo 2.3; bracket camera commands from the Director models; newer "H3" models reportedly prefer natural language [unverified]. | https://hailuoai.video/pages/blog/camera-movement-prompt-cheatsheet |
| Others worth a mention | Seedance 2.0 (ByteDance) is the rising challenger [3rd]. No official prompt guide read. | |
| Suno | **v6 family** since 2026-09-09 (v6, v6-wild, v6-mini); **v6.1 / v6.1-wild** since 2026-12-14 [official release notes]. Older models retired Sep 2026 [3rd]. | https://suno.com/blog/introducing-v6 , https://suno.com/release-notes |
| Udio | Downloads disabled since the Oct 2025 UMG deal; pivoting to licensed models [3rd, competitor blog]. Low priority target. | https://elevenlabs.io/blog/udio-alternatives (biased source) |
| ElevenLabs Music | Official prompting guide exists [official]. | https://elevenlabs.io/docs/overview/capabilities/music/best-practices |
| ElevenLabs TTS | Eleven v3 and **v4** share the same audio tags; v4 follows tags more reliably [official]. | https://elevenlabs.io/docs/best-practices/prompting/eleven-v3 |

### Cross-tool rules (apply in every pack)

1. **Prose beats keyword soup** for every current image model (Midjourney V8+, Nano Banana, GPT Image, Flux.2, Ideogram). "masterpiece, 8k, ultra detailed, trending on artstation" now degrades results [3rd for MJ; Google guide says "narrative scene, not keywords" [official]].
2. **Numbers beat adjectives**: mm lens, f-stop, seconds, BPM, key, hex color, aspect ratio, percent.
3. **Positive framing.** Google: write "empty cobblestone street", not "no cars" [official]. Veo: use a noun list of unwanted things, not "no/don't" [official]. Runway: "describe what you want to see" [official]. Exceptions: Midjourney `--no`, Suno Exclude field, GPT Image explicit exclusions ("no watermark, no extra text") [official], Flux.2 supports **no** negative prompts [official].
4. **Front-load what matters.** Flux.2 weights earlier text more [official]; Suno weights the start of the style field more [3rd]; MJ guide recommends subject first, parameters last [3rd].
5. **One change per turn for edits**, and always end with a **keep clause** ("Keep X, Y, Z identical. Change nothing else.") [official, Nano Banana and GPT Image both].
6. **Quote any in-image/in-video text and dialogue.** Exact words in quotes, plus position and type style [official, all].
7. **Label reference images by number and role** (subject from image 1, style from image 2, background from image 3) [official: OpenAI, Google, BFL].
8. **Per shot: one camera move + one subject action** (OpenAI Sora guide, Runway, Hailuo all say it in different words) [official].
9. **Sharpen, don't invent.** The translator should add craft terms and structure, and put any assumption it had to make on one line the user can veto (e.g. "Assumed 16:9, photoreal, no text.").
10. **Output format follows the target app.** Midjourney: one line with parameters at the end. Suno: three labeled blocks (Style / Lyrics / Exclude). Veo: prompt + separate audio sentences. Unknown app: tool-agnostic prose.

### Router hints (frontmost app / URL host -> target) [unverified, from general knowledge, not fetched]
`midjourney.com`, Discord (channel with `/imagine`) -> Midjourney | `labs.google` (Flow), `gemini.google.com`, `aistudio.google.com` -> Google image or Veo (check mode) | `chatgpt.com` + image intent -> GPT Image | `ideogram.ai` | `playground.bfl.ai`, `krea.ai`, `fal.ai` -> Flux | `klingai.com`/`kling.ai` | `runwayml.com` | `hailuoai.video` | `suno.com` | `elevenlabs.io` (music vs speech tab) | `udio.com`.

---

# PART 1: IMAGE

## 1.1 What each model wants

| Model | Style of prompt | Structure it likes | Negatives | Specific levers |
|---|---|---|---|---|
| **Midjourney V8.x / V9** | Sentences describing what you want to see, not instructions. Shorter = more creative freedom. [3rd] | Subject -> subject details -> context -> style/mood -> technical terms -> parameters last. V8.x truncates past 1,024 chars; V9 allows 4,096 and adds `--thinking` for hard prompts. [3rd] | `--no x` (note "no cake" in prose can produce cake). | See params table below. Text in quotes (best on V8.1+). |
| **Nano Banana (Gemini image)** | Narrative scene, "not keywords". [official] | **Subject + Action + Location/context + Composition + Style/specs** (text-to-image). **Change + Target + Material/color details + Keep clause** (edit). | Positive framing; negatives only for clean exclusions ("no logos, no watermarks") and removals. | Photographer's brief (camera, lens, film stock, light, imperfect texture, avoid list); HEX colors; name every light source ("lit only by the amber lamp"); numbered reference roles; thinking minimal/medium/high; 1K-4K+ output, many ratios; search grounding for facts. [official] |
| **GPT Image (2.x)** | Prose, lists or JSON-like all work; pick what is easy to update. [official] | State the result first (subject, intended use, composition, aspect ratio, placement constraints); for complex asks use labeled sections: scene / subject / details / constraints. | State exclusions directly ("no watermarks, logos, extra text, new elements") and pair with what should appear. | `quality` auto..max (raise for small text), `complexity` low/medium/high (use low for targeted edits), sizes multiples of 16, ratio 1:3..3:1, transparency must be asked for. For pixel-exact regions composite instead of prompting. [official] |
| **Flux.2 [pro]/[max]** | Prose; JSON schema also supported for production. | **Subject + Action + Style + Context**, ordered by importance. 10-30 words quick, 30-80 typical, 80+ complex. | **Not supported.** Say "sharp focus throughout", not "no blur". | Name camera body + lens + film stock ("Shot on Hasselblad X2D, 80mm, f/2.8"); era cues ("2000s digicam"); hex colors tied to a specific object ("color #0047AB"); up to ~8 reference images with roles; `prompt_upsampling`; prompt in the content's native language for cultural accuracy. [official] |
| **Ideogram (3.0 - 4.x)** | Plain language; no required format but a steady order helps. | "[image type] of [main subject], [action/placement], [setting], [lighting], [style]"; then framing and finish. | Not covered in the page I read [unverified]. | Quote any text; 3.0: keep under ~150 words; 4.5 accepts up to 10,000 chars including JSON; aspect ratio and quality are app controls, not prompt words; Magic Prompt expands a one-line summary (turn off for exact text/logo work [3rd]). [official] |

### Midjourney parameters (third-party table, verify against the official list)
Source: https://blakecrosley.com/en/guides/midjourney [3rd, page dated 2026-12-14].

| Param | Range / default | Use |
|---|---|---|
| `--ar W:H` | default 1:1; whole numbers; extreme ratios experimental | Always set for the use case (9:16 story, 16:9 hero, 4:5 feed, 2:3 poster, 3:2 photo). |
| `--s` / `--stylize` | 0-1000, default 100 (Low 50, High 250, Very High 750) | Low = follows prompt literally; high = more Midjourney "taste". Also scales personalization/moodboard influence. |
| `--chaos` | 0-100, default 0 | Variation between the 4 results. Raise for exploring. |
| `--weird` | 0-3000, default 0 | Experimental aesthetics. |
| `--raw` | flag | Less built-in styling; best for photoreal and when you wrote a detailed prompt. |
| `--sref` | code, URL, or `random` | Style transfer (not objects/people). `--sw` 0-1000 default 100. Not usable with moodboards. |
| `--p` | profile or moodboard id | Personalization. V8.x/V9 have no Global Profile; V8 profiles don't work in V7. |
| `--no` | words | Exclusions. |
| `--hd` | flag | 2048 px on V8.1+. `--q` is V7 only. |
| `--seed` | int | "99% identical" on V8/V9, not byte-identical. |
| `--exp` | 0-100 | Experimental aesthetics; above 25-50 can overwhelm stylize and personalization. |
| `--thinking` | flag, V9 only | Extra processing for complex prompts (costs more GPU). |
| `--tile` / `--tile x` / `--tile y` | flag | Seamless patterns; per-axis in V9. |
| Omni Reference `--oref`, `--ow` | **V7 only** | Not in V8.x/V9. The **Edit Model** (`--edit` on Discord, up to 4 images) replaces Omni Ref, Character Ref and Retexture on V8.1/8.2/V9. |
| `--niji 8` | | Anime/illustration line. Niji 8 replaces `--cref` with the edit feature. |

Rule for the pack: only append parameters when the target is Midjourney; never invent `--sref` codes or `--oref` URLs the user did not give. Default additions when the user said nothing: `--ar` (inferred from use), and `--raw` + lower `--s` for photoreal asks.

## 1.2 Prompt skeletons

**Midjourney (V8/V9)**
```
[Subject doing a specific thing], [key details: wardrobe, material, expression],
in [specific place, time of day], [shot size + angle + lens], [lighting recipe],
[medium or film stock], [palette: 2-3 colors, one accent], [mood in one concrete phrase]
--ar 16:9 --s 100 --raw [--no unwanted nouns] [--sref ... only if user gave one]
```

**Nano Banana / Gemini image**
```
Text-to-image: [Subject] [action] in [location/context]. [Composition: shot, angle, subject placement, negative space].
[Style/specs: camera + lens + film stock + light source + texture]. [Aspect ratio]. [Avoid: 3-5 specific slop traits].
Edit: [Change] [target by position/number] to [material/color/HEX]. Keep [list] identical. Change nothing else.
Multi-ref: Use image 1 for [role], image 2 for [role]. Output: [ratio, resolution].
```

**GPT Image**
```
Use case: [photo | ad | UI mockup | infographic | logo | sticker]
Scene/Subject: ...
Composition: [framing, placement, aspect ratio]
Style/lighting/materials: ...
Text (verbatim): "..." ; position; typography
Constraints: no watermark, no extra text, no new objects. Keep [x] unchanged (edits).
```

**Flux.2**
```
[Subject, most important first] [action], [style / camera + lens + film stock], [context/setting], [lighting], [color: object + hex].
(Complex multi-subject production: JSON with scene, subjects[{description, position, action}], style, color_palette, lighting, mood, background, composition, camera.)
No negatives. Positive restatements only.
```

**Ideogram**
```
A [image type: poster | product shot | logo | sticker | UI] of [main subject + details], [pose/action], [secondary elements],
[setting/background], [lighting + atmosphere], [framing], [style/finish]. Text: the headline reads "..." in [letter description, not a font name [3rd]], [color], [position].
```

## 1.3 Vibe dictionary: image (vague -> precise)

| Vague | Precise terms |
|---|---|
| make it cinematic | 2.39:1 or 21:9 frame, anamorphic lens (oval bokeh, horizontal flare), shallow depth of field, motivated practical lighting (window, lamp in frame), Cinestill 800T or Kodak Vision3 500T look with halation and grain, restrained teal shadows / warm skin grade, negative space, subject off-center |
| make it look professional / premium (product) | seamless paper sweep or matte surface, large softbox key + strip-light rim, controlled reflections, 100mm macro at f/8, centered or rule-of-thirds with clean negative space for copy |
| make it look real / photorealistic | "unretouched photograph", real camera + lens + film stock, available light, visible skin pores and flyaway hair, fabric weave, slight lens imperfections, candid not posed, ordinary location |
| less AI looking | drop "8k, masterpiece, ultra detailed"; add asymmetry, uneven light, mundane setting, off-center candid framing, motion blur on a passer-by, specific wear and dirt, phone or disposable-camera cues; `--raw` and lower `--s` in MJ |
| moody | low-key lighting, single source, deep shadows, desaturated palette with one accent color, haze, overcast or blue hour |
| dreamy | soft-focus diffusion (Pro-Mist look), pastel high-key, backlit haze, bloom on highlights, 85mm f/1.4, pale lifted blacks |
| gritty | 35mm grain, crushed blacks, hard on-camera flash, handheld off-level framing, desaturated, peeling textured walls |
| vintage | name the era and medium: 1970s Kodachrome, faded cyan dyes, light leaks, soft vignette, warm color cast |
| retro 80s | gated-reverb era: chrome and glass block, neon rim in magenta and cyan, VHS softness and scanlines, Memphis geometry - pick two, not all |
| clean / minimal | one subject, 60%+ negative space, flat even light, 2-3 color palette with hex, seamless background, crisp edges |
| luxurious | dark marble, brushed brass, velvet; warm low-key light; specular highlights on metal; restrained gold accent (#B08D57-type), generous empty space |
| epic | low angle, 16-24mm wide, tiny figure vs towering scale reference, atmospheric perspective, god rays through cloud break, dramatic sky |
| cozy | 2700K practical lamps, knit and wool textures, steam from a mug, rain on window, shallow depth of field, amber palette |
| futuristic / sci-fi | brushed aluminum and frosted glass, volumetric light, projected holographic UI, cool cyan on charcoal; avoid default "neon cyberpunk city" unless asked |
| cute | rounded forms, large head-to-body ratio, pastel palette, soft ambient occlusion, vinyl-toy or felt texture |
| flat design illustration | vector, flat shapes, 4-color palette with hex, no gradients, geometric simplification, uniform stroke weight |
| watercolor | wet-on-wet bleeds, cold-press paper grain, pigment blooms, unpainted paper white as highlights |
| anime | cel shading, hand-drawn key-frame look, 90s OVA palette, painterly background; use Niji for illustration styles |
| Pixar-style 3D (avoid trademark) | stylized 3D animated feature look, subsurface scattering on skin, soft global illumination, rounded appealing shapes |
| isometric | 30-degree isometric projection, orthographic, miniature diorama, tilt-shift softness, clean edges |
| logo | simple flat vector mark, strong silhouette, 1-2 colors, centered on white, scalable, no gradients, text only if quoted |
| UI mockup | "a screenshot of a real shipped app", exact labels in quotes, 8-pt grid, real content (names, numbers), no glossy device frame [OpenAI cookbook advice] |
| infographic | layout order top to bottom, headings in quotes, hex palette, consistent line-icon weight, exact figures supplied by user |
| pro headshot | 85mm f/2, soft window key, reflector fill, neutral backdrop, catchlights in eyes, eye-level |
| editorial / magazine | medium-format look, hard direct flash, saturated color blocking, art-directed pose, seamless paper, off-center crop |
| street photography | 35mm, f/8 zone focus, available light, candid decisive moment, passers-by in motion blur |
| product on white | pure white seamless sweep, soft contact shadow, 3/4 front angle, even softbox light, no props |
| food photography | 45-degree or overhead, side-backlit window light, steam, crumbs, matte props, 100mm macro, shallow depth of field |
| architecture | 24mm tilt-shift, verticals corrected, blue hour, one-point symmetry, interior balanced with exterior light |
| landscape | golden hour, foreground interest, f/11, layered planes, atmospheric haze, leading lines |
| macro | 1:1 magnification, razor-thin focus plane, ring-light highlights, water droplets, focus-stacked sharpness |
| aerial | drone at 90 m, top-down or 45-degree, long shadows at golden hour, geometric patterns |
| wide / establishing | 24mm, subject small in frame, readable environment, layered foreground-midground-background |
| close-up | 85-135mm, eyes on upper third line, shallow focus, skin texture visible |
| dramatic lighting | Rembrandt triangle on cheek, chiaroscuro, single hard key at 45 degrees, negative fill, dark background |
| soft lighting | large diffused source, overcast sky or softbox close to subject, wrap-around, low contrast |
| neon | name each source and side: magenta from camera-left, cyan from right, wet asphalt reflections, haze to catch the beams |
| golden hour | sun ~10 degrees above horizon, warm rim light, long shadows, gentle lens flare |
| blue hour | after sunset, deep blue ambient sky, warm practical lights glowing in windows, long exposure smoothness |
| studio lighting | three-point: key (softbox 45 degrees), fill (reflector), rim (strip light behind) |
| silhouette / backlit | expose for the sky, rim light on edges, subject near-black, clean horizon |
| sharp / crisp | f/8-f/11, deep focus, high micro-contrast, no softness filter |
| blurry background | 85mm f/1.8, strong subject separation, creamy bokeh, subject on a plane well away from the background |
| depth | foreground element in frame, mid-ground subject, hazy background; atmospheric perspective |
| colorful | choose a scheme: complementary pair with hex, 60/30/10 split; not "rainbow" |
| muted | desaturated earth tones, Kodak Portra 400 palette, low contrast, soft highlights |
| high contrast | hard light, deep blacks, bright specular highlights, graphic shadow shapes |
| black and white | monochrome, Tri-X 400 grain, deep blacks, controlled highlights, strong tonal separation |
| pop / bold | saturated primaries, hard flash, flat color blocking, graphic composition |
| miniature look | tilt-shift, high vantage point, saturated colors, shallow focus band |
| shot on a phone | candid iPhone photo, slightly blown highlights, smartphone HDR, flash on, JPEG compression feel |
| film look | name stock: Portra 400 (skin, pastel), Ektar 100 (saturated), Cinestill 800T (tungsten halation), Tri-X 400 (B&W grain) |
| hyperdetailed | do not say it; list the actual details (stitching, scratches, dust, pores, rivets) |
| Wes Anderson symmetry | bilateral symmetry, one-point perspective, centered subject, pastel palette, flat staging, deadpan expression |
| consistent character | verbatim character sheet reused every prompt (age, hair, skin tone, outfit, one signature item); reference images by role; MJ: Edit Model (V8+) or `--oref` (V7); Nano Banana: keep clause + vary pose per turn |
| fix the text | quote exact words, short strings, position + font description, "no other text", raise `quality` (GPT) / thinking high (Nano Banana) |
| wallpaper / background | 16:9 or 9:16, quiet center, low detail where icons sit, subtle gradient |
| YouTube thumbnail | 16:9, one bold subject, exaggerated expression, high contrast, max 3-4 words, safe margins |
| poster | 2:3, clear hierarchy (title > subhead > details), focal graphic, headline in quotes |
| sticker / icon | die-cut white border, flat vector, thick outline, transparent background (ask explicitly) |
| realistic skin / people | fine lines, pores, natural freckles, asymmetry, flyaway hairs; vary head angle and pose across a series |
| fix lighting from nowhere | name every light source and say "no other light sources" |

## 1.4 Anti-slop: image

**What generic AI output looks like:** glossy over-smooth skin and plastic sheen; perfectly centered, symmetrical, stock-photo pose; teal-and-orange or purple-blue neon on everything; dramatic god rays and floating dust; bokeh everywhere; the same "pretty" face; HDR over-sharpening; impossible hands, melted or invented text; generic "epic fantasy / cyberpunk city" backdrops; every surface perfectly clean.

**Terms and moves that avoid it**
- Specific imperfection: pores, scuffs, fingerprints, dust on lens, crumpled fabric, uneven paint.
- Real-world anchor: a named camera + lens + film stock; a real place type ("a Lisbon tram stop on a wet Tuesday") instead of "beautiful city".
- Odd compositions: subject at the frame edge, cropped limb, foreground obstruction, low or high vantage, empty space.
- Restricted palette: 2-3 colors, one hex-defined accent.
- Available/ordinary light, named sources; "unretouched, unposed" (OpenAI advice for realism).
- Say what to avoid in positive-leaning, specific form: "Avoid: airbrushed skin, HDR, CGI sheen, stock-photo posing" (Google's own example) [official].
- MJ: `--raw`, lower `--s`, moderate `--chaos`; personalization/moodboards for a house look.

## 1.5 Before/after: image

**1. Midjourney** (user says: "a cool cyberpunk city at night, make it cinematic")
```
A lone courier in a yellow rain jacket crossing a wet side street in Osaka at 2 a.m., steam venting from a ramen counter, hand-lettered shop signs, mixed neon and sodium-vapor reflections on the asphalt, shot from low across the street on a 35mm lens, shallow depth of field, Cinestill 800T halation around the lights, fine grain, shadows leaning teal with a single magenta sign as the only saturated accent --ar 21:9 --s 150 --raw --no watermark
```
Assumptions line: "Assumed 21:9 widescreen, one character for scale."
Terms flash: anamorphic frame, halation, 35mm, accent color.

**2. Nano Banana edit** (user says: "make the couch blue but don't change anything else")
```
Reupholster the sofa in deep cobalt velvet (#1F3A8A), keeping its seams and cushion shapes. Keep the room layout, window light, rug, wall art, the person's pose and the camera angle identical. Change nothing else.
```
Terms: change + target + material/hex + keep clause.

**3. GPT Image** (user says: "make a slide with our Q3 numbers, revenue 4.2M, up 18 percent, make it clean")
```
Use case: 16:9 investor slide, flat and uncluttered, like a real deck exported from Keynote.
Layout: title top-left "Q3 revenue", one large number "$4.2M" in heavy sans-serif, a green up-arrow with "+18% QoQ" beside it, a simple 4-bar chart below (values Q4 prior year to Q3: use only the numbers I give; no invented data).
Palette: off-white #F7F5F0 background, near-black #111 text, one green accent #1E9E5A.
Constraints: no gradients, no stock imagery, no decorative clutter, no extra text. Quality: high (small text).
```
Note: the model must flag that only two figures were supplied, so the chart is omitted or marked as placeholder (do not invent data) - assumption line.

**4. Ideogram** (user says: "a poster for a jazz night, vintage")
```
A vertical 2:3 gig poster in a two-color risograph print style, deep blue #1B2A6B and warm orange #F26B38 on cream paper with visible misregistration and grain. A silhouetted saxophonist stands center in front of a huge orange sun disc. The headline across the top reads "BLUE HOUR JAZZ" in tall condensed art-deco capitals; below it, smaller, in a clean sans-serif: "FRI 21 NOV - 9 PM - THE LANTERN ROOM". No other text.
```
Assumptions: date and venue are placeholders the user should replace (flag them).

---

# PART 2: VIDEO

## 2.1 What each model wants

| Model | Structure | Syntax and levers | Notes |
|---|---|---|---|
| **Veo 3.1 / Flow** [official] | **[Cinematography] + [Subject] + [Action] + [Context] + [Style & ambiance]** | Dialogue in quotes: `A woman says, "We have to leave now."` ; `SFX: thunder cracks`; `Ambient noise: hum of a starship bridge`. Audio in separate sentences; state explicitly if you want audio. Timestamp multi-shot: `[00:00-00:02] ... [00:02-00:04] ...`. **Ingredients to video** (reference images for character/object/scene/style, referenced by role). **First and last frame** for transitions. Clip lengths 4/6/8 s, 720p/1080p, 16:9 or 9:16. | Negatives: list nouns ("wall, frame"), not "no walls". Some advanced angles not officially supported. SynthID on all outputs. |
| **Kling VIDEO 3.0** | Subject, action, scene, camera, lighting/mood [official blog]; ImagineArt template Scene -> Characters -> Action -> Camera -> Audio & Style [3rd] | Auto multi-shot (describe coverage and rhythm) or Custom multi-shot: `[Shot 1: Wide shot] ...` with per-shot duration, size, perspective, camera movement; Director Mode up to 6 shots; shot length 1-15 s [3rd]. Native audio: speaker label + line + delivery together; Chinese, English, Japanese, Korean, Spanish incl. accents. Ambience as plain description ("subtle air-conditioner hum"). | Pacing words: slow (calm/suspense), steady (readable action), quick (energy). Keep subject description constant when scene/camera changes. |
| **Runway Gen-4.5** [official academy + help] | T2V: `[Camera] shot of [subject] [action] in [environment]. [Supporting details]`. I2V: `The camera [motion] as the subject [action]. [Additional details]` | Clarity beats structure; start simple, add detail. I2V: image is the first frame, so **describe motion only**. Remove conflicting implied motion in the source image. Reduce cuts with "Continuous, seamless shot." Lock camera with "The locked-off camera remains perfectly still." Timestamps `[00:01] X occurs.` allowed. | Avoid negative phrasing, vague/conceptual language, conflicting instructions, multi-paragraph over-specification. Chain long scenes by feeding the last frame as the next input. |
| **Hailuo 2.3 (Director grammar)** [official blog] | `[Camera command(s)] + short scene + what should stay constant` | 15 bracket commands: `[Push in] [Pull out] [Zoom in] [Zoom out] [Pan left] [Pan right] [Tilt up] [Tilt down] [Truck left] [Truck right] [Pedestal up] [Pedestal down] [Tracking shot] [Shake] [Static shot]`. Commas inside one bracket = simultaneous moves (1-2 is plenty, 3 stacks used in presets); separate brackets = sequence, placed where the action happens. Presets: orbit left = `[truck left, pan right, tracking shot]`, upward reveal = `[push in, pedestal up]`. | One grammar per prompt; do not contradict ("push in" + "camera stays still"). Newer models also accept plain language [official blog]; "H3 / V2" may not support brackets [unverified]. |
| **Sora 2 (archived)** [official, archived] | Prose scene + cinematography block + actions list + dialogue block | Short clips follow better; 4-8 s; "stitch two 4-second clips" advice; give each shot one camera setup, one action, one lighting recipe; reuse identical phrasing for subject and light across shots; name 3-5 palette colors. | Service closing; keep only as a pattern. |

### Shot language cheat sheet (use in every video pack)
- **Shot sizes:** ECU (extreme close-up), CU, MCU, medium, cowboy (mid-thigh), full, wide, establishing/EWS.
- **Angles:** eye level, low angle (power), high angle (vulnerability), bird's-eye/top-down, worm's-eye, Dutch/canted, over-the-shoulder, POV. (Veo list, [official])
- **Moves:** static/locked-off, pan, tilt (camera rotates); **dolly in/out, truck left/right, pedestal up/down** (camera physically moves); zoom (lens, not camera - flatter than a dolly); crane/jib; arc/orbit; handheld; whip pan; crash zoom; push-in; tracking/follow; aerial/drone; FPV; dolly zoom (vertigo effect). (Veo + Runway + Hailuo lists, [official])
- **Lens/focus:** wide-angle (24mm), natural (35/50mm), portrait (85mm), telephoto compression (135mm+), shallow vs deep depth of field, rack focus, split diopter, macro, fisheye, anamorphic flare. [official, Veo]
- **Pacing:** slow motion, time-lapse, speed ramp, real-time; rhythm of cuts (one long take vs 0.5-1 s cuts).
- **Transitions/edit terms:** match cut, jump cut, smash cut, whip-pan transition, dissolve, montage. [official, Veo]
- **Consistency:** reference images by role (Veo ingredients, Kling elements/Omni), repeat the identical character description each shot, last frame -> first frame (Runway), same lighting recipe line in every shot.
- **Audio (Veo, Kling, Sora-style):** dialogue in quotes with speaker and tone; `SFX:`; `Ambient noise:`; optionally a music cue line. Keep dialogue short (a 4 s shot fits one or two short lines [official, OpenAI archived]).

## 2.2 Prompt skeletons

**Veo 3.1 / Flow**
```
[Shot size + angle + camera move + lens]. [Subject with 2-3 identifying details] [one visible action] in [place, time of day, weather].
[Lighting: source + quality]. [Style: film stock / era / palette], [mood].
Dialogue: [Name] says in a [tone] voice, "..."   (only if requested)
SFX: ...   Ambient noise: ...   (audio on separate lines)
Multi-shot: [00:00-00:03] ... [00:03-00:06] ... (each with its own camera move)
```

**Kling 3.0 multi-shot**
```
Setting: [place, time, light, palette]. Characters: [name: fixed description].
[Shot 1: Wide, 3s] [camera move] [action]. [Shot 2: Medium close-up, 2s] ... 
Audio: [speaker, line, tone] ; Ambience: [plain description]. Style: [look].
```

**Runway Gen-4.5**
```
T2V: [Camera move] [shot size] of [subject] [action] in [environment]. [Lighting/style in one clause].
I2V: The camera [slowly pushes in / orbits left / stays locked-off] as the [general noun] [single motion]. [Only new/changing elements described].
```

**Hailuo**
```
[Push in] The camera pushes in slowly and steadily toward [subject] as [one action]. [What stays constant: light, framing].
Sequence: A man picks up a book [Pedestal up], then begins reading it [Static shot].
```

## 2.3 Vibe dictionary: video

| Vague | Precise terms |
|---|---|
| make it cinematic | 24 fps motion cadence, anamorphic look with horizontal flare and oval bokeh, shallow depth of field, slow dolly-in, motivated lighting (window/practicals), subtle film grain, restrained teal-orange grade, held compositions |
| epic reveal | crane up or pedestal up from low foreground to wide vista, hero subject small against scale, god rays, orchestral swell under SFX |
| dramatic | slow push-in, low-key light, ECU on eyes, held beat before action, shallow depth of field |
| tense / suspense | slow creeping dolly-in, slight Dutch angle, handheld micro-jitter, subject static in deep background, shadows, low drone and silence |
| smooth | Steadicam/gimbal glide, constant slow speed, no jitter, "smooth tracking shot" |
| raw / handheld | handheld, natural camera shake, imperfect framing, available light, quick reframes |
| documentary | handheld long lens, natural light, interview framing (subject off-center, looking past camera), ENG camera look |
| UGC / TikTok style | vertical 9:16, selfie POV, phone camera, arm's-length framing, natural light, direct-to-camera speech, slight shake |
| fast-paced / energetic | 0.5-1 s shots, whip pans, crash zooms, speed ramps, motion blur, cut on the beat |
| slow / calm | locked-off or very slow dolly, long takes, slow motion at 120 fps feel, ambient sound only |
| slow motion | high-speed 120-240 fps look, fine particles hang in air, smooth motion blur, sound stretched or muted |
| time-lapse | fixed camera, clouds and light shifting, shadows sweeping, day-to-night transition |
| orbit / 360 | arc shot circling the subject at constant radius, 180-degree or full circle over the clip, keep subject centered |
| follow / chase | tracking shot behind the subject at shoulder height, camera matching pace, slight lag |
| dolly zoom | vertigo effect: dolly out while zooming in, background stretches, subject size constant |
| drone shot | aerial rising or descending flyover, wide field, steady motion |
| FPV | fast FPV drone dive and bank through the space, wide lens, speed ramps |
| POV | first-person, hands visible in frame, head-bob, limited peripheral view |
| over-the-shoulder | shoulder and back of head in foreground soft, subject in focus, two-shot dialogue coverage |
| product shot | slow macro slider along surface, turntable rotation, studio sweep, highlight rolling across edge, shallow focus |
| hero shot | low angle, slow push-in, rim light, shallow depth, subject fills 60% of frame |
| establishing shot | wide or aerial, show time of day and weather, layered ambient audio |
| smooth transition | match cut on shape or motion, whip-pan transition, first/last frame (Veo) for morphs |
| hit harder / punchy | tighten shot length, speed ramp into impact, camera shake on hit, SFX impact on the frame, hard cut to black |
| emotional | close-up, shallow depth of field, slow push-in, soft backlight, held beat, no cuts, quiet room tone |
| romantic | golden hour, warm light, slow motion, soft focus, shallow depth of field, gentle camera drift |
| horror | low-key, long static takes, subject barely visible in deep background, slow zoom, flickering practical light, ambient drone |
| comedy | locked-off wide, deadpan hold, clean framing for physical gag, natural audio |
| action | handheld tracking, whip pans, debris and motion blur, shutter-angle choppiness, short shots, impact SFX |
| noir | hard side light, venetian-blind shadows, black and white or desaturated, smoke, low angle |
| sci-fi | anamorphic, cool cyan light, volumetric haze, clean surfaces, ambient hum SFX |
| vintage / retro film | 16mm film grain, halation, gate weave, 1970s zoom lens, faded color, soft vignette |
| found footage / VHS | handheld camcorder, timestamp overlay, tracking noise, low resolution, auto-focus hunting |
| anime | 2D hand-drawn anime, limited animation on 2s, painted backgrounds, speed lines |
| stop-motion / claymation | 12 fps stepped motion, visible fingerprints on clay, tabletop lighting |
| commercial / ad | polished high-key lighting, hero product framing, clean background, slow glide, brand-color accent |
| luxury | slow glide, macro on texture (leather, metal), low-key light, gold specular edges, minimal sound |
| corporate / explainer | locked or slow slider, even soft light, clean office background, simple readable motion |
| cinematic lighting | motivated key through a window, practicals visible in frame, haze to show beams, deep shadow side |
| realistic | live-action photoreal, natural physics, believable weight, no CGI sheen, real location |
| reduce "AI wobble" | one subject, one action, one camera move; shorter shot; avoid hands doing detailed tasks; avoid crowds; add "steady, natural motion" |
| natural movement | slower, smaller motion; give weight and inertia ("heavy boots, deliberate steps"); blinking, breathing; don't move subject and camera dramatically at the same time |
| consistent character | identical description every shot (age, hair, outfit, one prop); reference images by role; same lighting recipe; last frame as next first frame |
| dialogue / lip sync | `Name says in a [tone] voice, "line"`; one or two short lines per 4-8 s; label speakers (Kling); state language and accent |
| sound design | `SFX:` impacts, footsteps, cloth; `Ambient noise:` room or street layer; optional music cue line |
| background music (video) | specify a score line: "low brass drone building under the scene" (Veo can generate a soundtrack [official]) |
| slow burn pacing | long takes, a push-in that never cuts, delayed reveal, sparse sound |
| shot size ladder | wide -> medium -> close-up -> ECU to build intimacy; reverse to release |
| camera height | eye level (neutral), low (power), high (smallness), bird's-eye (map), worm's-eye (monumental) |
| lens feel | 24mm wide and distorted edges; 35mm natural; 50mm neutral; 85mm flattering; 135mm compressed background |
| parallax / depth | foreground elements (leaves, railing) passing as the camera trucks sideways |
| locked camera | "locked-off camera remains perfectly still" (Runway) / `[Static shot]` (Hailuo) / "static, tripod" (Veo) |
| day to night | time-lapse transition, practical lights switching on, sky gradient shifting |
| seamless loop | end frame matches first frame; ambient motion only (steam, flicker); no camera move |
| continuous take / oner | "Continuous, seamless shot", no cuts, subject passes through spaces, longer duration |
| vertical for Reels/Shorts | 9:16, subject centered in the safe zone, large readable action, text-free lower third |
| split diopter / two planes | sharp foreground and background with soft band between (Veo lists "split diopter effect") |
| rack focus | focus shifts from foreground object to background subject within one shot |
| match cut | cut on matching shape/motion (spinning wheel to clock), set up with first/last frame |
| make the energy build | accelerate camera move and shot length over time; stack audio layers; end on release |

## 2.4 Anti-slop: video

**Generic AI video looks like:** every shot a slow floating push-in or orbit; everyone smiling at camera; hands that morph; golden-hour glow on everything; lens flare overload; "pretty but nothing happens"; teeth and mouths uncanny; faces drift across shots; silky motion with no physical weight; soundtrack of generic uplifting piano.

**Terms and moves that avoid it**
- Give each shot a **purpose and a verb**: not "a woman in a kitchen", but "she wipes flour from her hands, glances at the oven timer, and turns".
- **One camera move, one action** per shot; vary shot size across the sequence; allow cuts (Kling multi-shot, Veo timestamps).
- Physical specificity: materials, weights, weather, dust, steam, reflections, fabric reacting to wind.
- Motivated light: say where the light comes from.
- Real sound: ambient room tone plus 1-2 SFX tied to on-screen events.
- Imperfection: breath, blinks, a stumble, slightly late camera reframes.
- Use reference images for faces/products rather than describing at length.
- Keep prompts short for Runway/I2V; long for Veo/Kling only where it adds a visible fact.
- Do not stack three contradictory style words ("cinematic documentary anime").

## 2.5 Before/after: video

**1. Veo 3.1 in Flow** (user says: "cinematic shot of a guy walking in the rain, with sound")
```
Slow tracking shot from behind at shoulder height, 35mm lens, shallow depth of field, following a man in a dark wool coat walking along a wet empty street at night, collar up, hands in pockets; he slows and glances at a lit phone-booth glowing red at the corner. Light from sodium streetlamps and the red booth reflects on the asphalt; light rain streaks through the beams. Muted blue-green shadows, subtle film grain, melancholic.
SFX: steady rain on pavement, footsteps with a slight splash.
Ambient noise: distant traffic, a far-off siren fading.
No dialogue, no music.
```
Terms: tracking shot, 35mm, motivated light, SFX/Ambient lines.

**2. Kling 3.0 multi-shot** (user says: "15 second ad for my sneaker, energetic")
```
Setting: rooftop at golden hour, concrete and chain-link, warm orange backlight. Product: white leather low-top sneaker with a neon-green heel tab (keep identical in every shot).
[Shot 1: Extreme close-up, 3s] The camera pushes in fast on the sneaker lacing as a runner ties it, snap-tight.
[Shot 2: Wide shot, 4s] Low angle tracking left as the runner sprints across the rooftop, dust kicks up, shallow focus on the shoes.
[Shot 3: Medium close-up, 4s] Whip pan to the runner's face, eyes locked ahead; a crash zoom on the heel tab.
[Shot 4: Product hero, 4s] Locked low shot, sneaker lands center frame, slow-motion dust ring, final hold.
Audio: driving 128 BPM electronic beat, sharp shoe-hit SFX on each landing, wind. No dialogue.
```

**3. Runway Gen-4.5 image-to-video** (user says: "make this photo move, make it epic")
```
The camera slowly pushes in as the woman turns her head toward the distant mountains. Wind moves her hair and the long grass. Continuous, seamless shot.
```
Note: 1 camera move + 1 action; the image supplies subject and look; "epic" is delivered by scale and motion, not adjectives. Assumption line: "Kept it to a slow push-in; say 'orbit' for more drama."

**4. Hailuo 2.3** (user says: "orbit around my red bike on a street")
```
[Truck right, Pan left, Tracking shot] The camera circles smoothly to the right around the red bicycle leaning on a cobblestone wall, keeping it centered as the warm evening light and string lights in the background stay constant.
```

---

# PART 3: MUSIC

## 3.1 What each tool wants

| Tool | Structure | Details |
|---|---|---|
| **Suno v6 / v6.1** [official release notes + 3rd] | **Style field**: genre, subgenre, tempo/energy, key instruments, vocal style, production, mood. **Lyrics field**: words + structure tags in square brackets. **Exclude field** for unwanted elements. | v6 understands "musical terms for vocals, instrumentation, structure, mood, references, overall feel" [official]; v6.1 "better follows detailed prompts and specific instructions" [official 2026-12-14]. 4-7 descriptors is the working range; 10+ muddies [3rd]. Style field cap ~1,000 chars on v5/v5.5 [3rd, unverified for v6]. Put the most important descriptors first [3rd]. BPM is approximate guidance, not a lock [3rd]. Sections: `[Intro] [Verse 1] [Pre-Chorus] [Chorus] [Post-Chorus] [Bridge] [Breakdown] [Build] [Drop] [Interlude] [Outro] [End]`; parameterized tags `[Verse: whispered vocals, acoustic guitar only]` [3rd, tested on v5.5, not v6]. Vocal tags: `[Male Vocal] [Female Vocal] [Duet] [Choir] [Rap] [Spoken Word] [Whisper] [Ad-lib] [Backing Vocals]`. Instrument tags: `[Guitar Solo] [Piano Solo] [Strings Rise] [Percussion Break]`. Dynamics: `[Fade In] [Fade Out] [Silence] [Crescendo]`. No official "no vocals" tag: use the instrumental toggle and `[Instrumental]`. Natural-language editing in v6: "Change the chorus so it's sung by a gospel choir"; "Sample the riff at 0:45, isolate the guitar, build a beat around it" [official]. Models: v6 (precise), v6-wild (varied), v6-mini (free) [official]. Sliders: Weirdness, Style Influence, Audio Influence; v6 "Variety" (0 = keep style text as written) and Max Mode [3rd]. Artist names are unreliable/filtered: use descriptive equivalents [3rd]. |
| **Udio** | Segment-first: prompt a verse, listen, extend [3rd]. Describe texture, add BPM, stack genre tags. | Downloads off since Oct 2025 [3rd]; deprioritize. |
| **ElevenLabs Music** [official] | Every prompt answers five questions: **genre, mood, instrumentation, tempo, production era**; unanswered ones fall to "the most statistically average choice". | BPM and key hold tempo and harmony ("130 BPM", "A minor", time signatures like 6/8). Production words are obeyed: sidechained, close-mic'd, bone-dry, dead room, cavernous, plate reverb, tape echo, tape saturation, wow and flutter, dusty vinyl crackle, slapback. Narrate arrangement in order: "start with", "just", "then bring in", "after four bars"; mark silences explicitly. Vocals: whispered, belted, conversational, deadpan, stacked harmonies; two singers harmonizing in C. Isolation: "solo piano in C minor", "a cappella female vocals". Loops: state bars + BPM + key + exclusions. Length: "60 seconds" or auto. Lyrics: written by model unless supplied; "instrumental only" to remove vocals; timing cues "lyrics begin at 15 seconds", "instrumental only after 1:45". Reference audio (~30 s) + a prompt for what changes. Longer prompts are not always better. Composition plans give per-section styles (see its separate guide; not read). |

## 3.2 Prompt skeletons

**Suno v6.x** (three blocks the app should output)
```
Style: [genre / subgenre], [era or scene], [tempo word + BPM], [2-3 specific instruments], [vocal descriptor: gender + tone + technique], [production: 1-2 mix terms], [mood]
Lyrics:
[Intro: sparse, <instrument>]
[Verse 1]
...
[Pre-Chorus: building, drums enter]
[Chorus: <vocal change>]
...
[Bridge: stripped down]
[Chorus]
[Outro: fade out]
[End]
Exclude: [instruments or traits to avoid]
Suggested sliders: Weirdness ~40 / Style Influence strong (only if the user cares)
```

**ElevenLabs Music**
```
[Genre/subgenre + era], [BPM], [key], [mood]. [Instrumentation, 3-5 items]. [Production terms].
Arrangement: Start with [x] for [n] bars, then bring in [y]; [vocal direction]; [silence/break]; ends on [hard stop | fade].
[Length]. [Lyrics: provided | instrumental only]. [Timing cues].
```

**Udio** (low priority)
```
[Genre stack: 2 tags], [mood], [instruments], [BPM]. Generate section by section: verse first, then extend.
```

## 3.3 Vibe dictionary: music

| Vague | Precise terms |
|---|---|
| make it hit harder | punchy tight kick, sidechained bass, parallel-compressed drums, transient-heavy snare, aggressive drop, wide stereo synths, saturated loud master, silence before the drop |
| more energy | +10-20 BPM, four-on-the-floor kick, driving eighth-note bass, snare-roll build, bigger chorus lift |
| chill | 70-90 BPM, mellow Rhodes, soft brushed drums, tape saturation, vinyl crackle, laid-back swing |
| lo-fi | dusty drum break, tape wow and flutter, muffled highs, min9/maj7 jazz chords, 70-85 BPM swung, vinyl crackle |
| cinematic / epic | hybrid orchestral, low brass and taiko, string ostinato, braams, risers, long build to a full-orchestra climax |
| emotional | minor key, solo piano or cello, intimate close-mic'd vocal, slow build, rubato, sparse arrangement |
| sad / heartbreak | minor key, 60-75 BPM, slow piano or acoustic guitar, breathy close vocal, long reverb tail, strings entering late |
| happy / uplifting | major key, 115-128 BPM, bright acoustic strum, handclaps, whistled hook, sing-along chorus |
| dark | minor, sub bass, detuned synths, dissonant intervals, sparse percussion, low drone |
| dreamy | shimmer reverb, chorus-washed guitars, wide pads, ethereal layered vocals, slow tempo |
| nostalgic | name the decade; analog polysynth, tape saturation, gated reverb snare, warm mid-tempo |
| 80s | LinnDrum or gated reverb snare, DX7 e-piano, analog polysynth pads, chorus guitar, 100-120 BPM |
| 60s soul / Motown | tambourine on 2 and 4, dry live drums, Wurlitzer, baritone sax, call-and-response backing vocals |
| warm / analog | tape saturation, tube compression, rounded highs, vintage ribbon-mic character |
| clean / modern pop | polished, tight vocal stack, sidechain pump, bright top end, crisp 808s, 100-120 BPM |
| raw / live | room mics, bleed, one-take feel, imperfect timing, amp hum |
| big chorus | stacked harmonies, gang vocals, widen guitars, drums lift in pre-chorus, key-change option |
| catchy / hooky | short repeated melodic hook, call-and-response, 4-bar loop, simple syllables, hook in first 15 s |
| groovy | swung sixteenths, syncopated bass, ghost notes, pocket drums, tight rhythm section |
| danceable | four-on-the-floor, 120-128 BPM, off-beat hi-hats, build and drop structure |
| heavy | down-tuned palm-muted guitars, double kick, aggressive vocals, wall of sound |
| aggressive vocals | raspy, shouted, gritty belt, screamed accents |
| smooth vocals | breathy, intimate, close-mic'd, soft consonants, light vibrato |
| powerful vocals | belted, soaring, chest voice, stacked harmonies, big reverb |
| rap flow | fast triplet flow, internal rhymes, ad-libs, dry vocal up front |
| trap | 130-145 BPM half-time, 808 slides, rolling hi-hat triplets, dark pad, vocal ad-libs |
| drill | 140 BPM, sliding 808, sparse snare, eerie piano, staccato hats |
| boom bap | 85-95 BPM, dusty swung drum break, sampled keys, scratch hook |
| house | 122-126 BPM, four-on-the-floor, offbeat open hats, piano stabs, filtered bass |
| techno | 128-140 BPM, driving kick, hypnotic 16th-note sequence, minimal, long builds |
| drum and bass | 170-176 BPM, amen break, reese bass, rolling sub |
| ambient | no drums, evolving pads, field recording textures, long reverb tails |
| synthwave | 100-120 BPM, arpeggiated polysynth, gated drums, neon nostalgia, detuned pads |
| folk | fingerpicked acoustic guitar, close-mic'd vocal, harmony, fiddle or upright bass |
| country | acoustic strum, pedal steel, twangy telecaster, storytelling vocal, 2-step beat |
| jazz | walking upright bass, brushed drums, comping piano, swung, trumpet or sax solo |
| gospel | choir stacks, Hammond B3, handclaps, call-and-response, soaring lead |
| afrobeats | 100-110 BPM, syncopated log drum and percussion, plucked guitar, smooth melodic vocal |
| reggaeton | dembow rhythm ~95 BPM, deep bass, Latin percussion, melodic rap-singing |
| K-pop | genre-switching sections, bright hook, tight harmonies, big pre-chorus, polished production |
| cinematic trailer | slow ominous build, taiko hits, braams, risers, silence before final hit |
| game music | loopable, no hard ending, mid-dynamic range, motif first 4 bars, modular layers |
| background music for a video | instrumental only, low dynamic range, no lead vocal, sits under voice-over, mellow groove |
| night drive | synthwave or dark pop, 95-110 BPM, arpeggios, reverb-soaked pads, steady kick |
| wide / spacious | wide stereo, long plate reverb, widened pads, ambience tails |
| intimate | dry, close-mic'd, soft dynamics, quiet room, breath audible |
| punchy mix | tight transients, compressed drums, tamed low-mids, forward kick and snare |
| vocal-forward | lead vocal upfront in mix, lighter backing, minimal competing mids |
| bass heavy | sub bass, 808, long tail, sidechained to kick |
| bright / airy | high-end sheen, air on vocals, shimmer pads, open hi-hats |
| gritty | tape distortion, bitcrushed drums, overdriven bass, dirty guitar |
| minimal | sparse arrangement, few elements, space between notes, quiet dynamics |
| lush | layered strings, wide pads, harmonies, rich reverb |
| build-up and drop | riser, snare roll, filter sweep, silence beat, drop with full kick and bass |
| ending | hard stop, fade out, ritardando, final ring-out chord (say which) |
| key and mode feeling | minor = melancholy; Dorian = cool and wistful; Lydian = wonder; Mixolydian = bluesy and open |
| instrumental only | Suno: instrumental toggle + `[Instrumental]` in lyrics + vocals in Exclude; ElevenLabs: "instrumental only" |
| sound like [artist] | describe it: era, vocal timbre, instruments, production, tempo (artist names are unreliable [3rd]) |
| loopable | state bars + BPM + key; no intro or ending; "four bars, seamless loop" |
| make it weirder | Suno: v6-wild or raise Weirdness; ElevenLabs: give one impossible property ("a dial-up modem harmonised by a gospel choir") |
| less generic | swap genre for subgenre + decade + a specific instrument + a specific room or recording condition |

## 3.4 Anti-slop: music

**Generic AI music looks like:** default radio pop with mid-tempo drums and a 4-chord loop; lyrics full of "neon", "city lights", "echoes", "fire", "rise"; chorus that is the same energy as the verse; uniformly compressed loudness; stock "epic cinematic" builds; vague genre ("pop rock") and a smooth, anonymous vocal; vocal doubling everywhere.

**Terms and moves that avoid it**
- Subgenre + era + one scene reference ("bedroom pop, 2019, SoundCloud lo-fi").
- 2-3 **specific instruments** instead of "full band" (Rhodes, brushed snare, upright bass).
- A production fingerprint: tape saturation, close-mic'd, dead room, plate reverb, sidechain, parallel compression, bone-dry vocal.
- A vocal descriptor that names tone **and** technique (breathy alto, close-mic'd, little vibrato, conversational).
- Section tags that change something each time (`[Verse: spoken, sparse]` -> `[Chorus: stacked harmonies, drums enter]`).
- Concrete lyric nouns and verbs (a street name, a specific object); one proper-noun-level detail per verse.
- Use the Exclude field for tropes; use v6-wild or Weirdness to break out of defaults; keep the style list to 4-7 items.
- ElevenLabs: decide all five questions; do not leave tempo/era to the default average.

## 3.5 Before/after: music

**1. Suno** (user says: "sad lo-fi song about missing my ex, female voice")
```
Style: lo-fi bedroom pop, slow 72 BPM, warm Rhodes and muted nylon guitar, brushed drums, soft sub bass, breathy close-mic'd female vocal with little vibrato, tape saturation, vinyl crackle, wistful
Lyrics:
[Intro: Rhodes only, vinyl crackle]
[Verse 1]
(write 4 lines with concrete images: two mugs, her side of the bed, the unread message)
[Pre-Chorus: drums enter, soft]
[Chorus: stacked quiet harmonies]
(hook line repeated)
[Verse 2]
[Chorus]
[Bridge: stripped down, voice and guitar only]
[Chorus]
[Outro: fade out]
[End]
Exclude: autotune, heavy bass drops, big synths, rap
```
Assumption line: "Assumed instrumental detail; lyrics placeholders (the user did not give words)."

**2. Suno / ElevenLabs** (user says: "epic trailer music, no vocals")
Suno:
```
Style: cinematic orchestral trailer, hybrid, 85 BPM building to 140, low brass and taiko, string ostinato, braams, risers, choir "ahh" pads only at climax, huge dynamics, wide stereo, tense then triumphant
Lyrics:
[Instrumental]
[Intro: low drone, sparse taiko]
[Build: strings ostinato enters, risers]
[Breakdown: silence for one beat]
[Drop: full orchestra and taiko, brass theme]
[Outro: final hit, long ring-out]
Exclude: vocals, lyrics, pop drums
```
ElevenLabs alternative: "cinematic hybrid trailer score, D minor, 90 BPM, 90 seconds, instrumental only. Start with a low cello drone for 8 bars, then bring in taiko and string ostinato, rising snare-roll build, one bar of silence, then full brass theme with taiko hits, ending on a hard stop with a long cavernous reverb tail."

**3. ElevenLabs Music** (user says: "background music for my YouTube video, chill but not boring")
```
Mellow instrumental hip-hop, 84 BPM, E minor, relaxed and warm. Dusty swung boom-bap drums, tape-warm upright bass, muted Rhodes chords, a sparse vibraphone motif every four bars. Close-mic'd, dry drums, light tape saturation, no vocals. Start with Rhodes and bass for four bars, then bring in the drums; drop the drums for two bars at 0:45 and return. 90 seconds, loops cleanly, instrumental only.
```
Note: "chill but not boring" translated to a motif plus a mid-track drop-out; low dynamic range for under voice-over.

**4. Suno edit in v6** (user says: "make the chorus hit harder")
```
Rework only the chorus: double-time the kick pattern to four-on-the-floor, add sidechained saturated bass and wide stacked octave harmonies, bring in a gospel choir on the last line, and keep the verses and lyrics unchanged.
```
Note: v6 supports natural-language section edits [official]; the pack should keep the "keep unchanged" clause.

---

# PART 4: VOICE / TTS DIRECTION (brief)

Source: https://elevenlabs.io/docs/best-practices/prompting/eleven-v3 [official] and https://elevenlabs.io/docs/help-center/product/core-capabilities/text-to-speech/how-do-audio-tags-work-with-eleven-v3-and-v4 .

- **Tags** in square brackets, placed right before the words they change. Categories: voice/delivery and emotion (`[laughs]`, `[laughs harder]`, `[whispers]`, `[sighs]`, `[exhales]`, `[sarcastic]`, `[curious]`, `[excited]`, `[crying]`, `[mischievously]`), sound effects (`[applause]`, `[gunshot]`, `[explosion]`), experimental (`[strong French accent]`, `[sings]`). Voice-quality tags like `[low, gravelly voice]`. Tags can be combined.
- **Pauses and emphasis:** ellipses for weight/pauses, CAPITALS for emphasis, normal punctuation for rhythm. **v3/v4 do not support SSML `<break>`**.
- **Fit the voice:** tags work best when the delivery exists in the voice's training data; v4 follows tags more reliably; use v4 for Professional Voice Clones and Voice Library voices.
- **Settings:** for maximum expressiveness use Creative/Natural stability, not Robust [official snippet]. Speed 0.7-1.2.
- **Multi-speaker:** label lines "Speaker 1:" and put tags before the line they modify; interruptions with dashes and `[interrupting]`.
- Avoid tags that read as sound cues by accident (a `[whispering]`-type tag on a voice never trained to whisper may fail).

**Before/after 1:** "read this like a calm narrator, then get a bit dramatic" ->
`[calm, measured narration] The lighthouse had been dark for years. [softly] Tonight, though... a single light flickered on the hill. [building, urgent] And then another. And ANOTHER.`

**Before/after 2:** "support agent, friendly, apologetic" ->
`[professional, warm] Thanks for holding. [sympathetic] Oh no, that sounds frustrating. [reassuring] Let's get it working together.`

---

# PART 5: Notes for the pack author

- **Video and music targets differ most in output format.** Treat each as its own target pack with a fixed output template (Veo: prompt + audio lines; Kling: shot list; Runway: motion-only for I2V; Hailuo: brackets; Suno: Style/Lyrics/Exclude; ElevenLabs Music: single prompt).
- **Routing signal for I2V:** if the user says "this photo / this image" or the app shows an uploaded image, use the motion-only template (Runway) and avoid re-describing the image.
- **Write lyrics or not?** Decision for the founder: default to a lyric skeleton with placeholder lines marked "(write ...)" unless the user dictated words; full lyrics only when asked. Sharpen, don't invent.
- **The "+ terms" flash** for these domains should show craft terms, e.g. "+ anamorphic, + halation, + motivated light, + sidechain, + rack focus".
- **Versions drift fast.** Keep a `version_notes` block at the top of each target pack with a "last verified" date; re-verify the items tagged [unverified] above before shipping:
  1. Midjourney official V9 release notes and `--oref`/`--q` status.
  2. Suno v6.1 bracket-tag behavior (the tag lists are from v5.5 testing) and the style-field character limit.
  3. Hailuo bracket support on newer models; Kling 4.0 existence; Sora API end date.
  4. Nano Banana current model name and thinking-level parameter names.
  5. ElevenLabs Music composition-plan syntax (separate guide not read).

## Sources (all fetched or surfaced this session)
- Midjourney: https://docs.midjourney.com/docs/parameter-list (403 to fetcher), https://blakecrosley.com/en/guides/midjourney (3rd), https://completeaitraining.com/news/midjourney-releases-v9-image-model-with-longer-prompt/ (3rd)
- Google image: https://cloud.google.com/blog/products/ai-machine-learning/ultimate-prompting-guide-for-nano-banana , https://deepmind.google/models/gemini-image/prompt-guide/ , https://blog.google/products/gemini/prompting-tips-nano-banana-pro/
- OpenAI image: https://developers.openai.com/cookbook/examples/multimodal/image-gen-models-prompting-guide
- Flux.2: https://docs.bfl.ai/guides/prompting_guide_flux2
- Ideogram: https://docs.ideogram.ai/using-ideogram/getting-started/prompting-guide/2-prompting-fundamentals
- Veo: https://cloud.google.com/blog/products/ai-machine-learning/ultimate-prompting-guide-for-veo-3-1 , https://docs.cloud.google.com/vertex-ai/generative-ai/docs/video/video-gen-prompt-guide , https://deepmind.google/models/veo/prompt-guide/
- Kling: https://kling.ai/blog/kling-ai-prompt-guide , https://kling.ai/blog/kling-video-3-director-mode-multi-shot-tutorial , https://blog.fal.ai/kling-3-0-prompting-guide (3rd)
- Runway: https://academy.runwayml.com/prompt-guide , https://help.runwayml.com/hc/en-us/articles/48324313115155-Image-to-Video-Prompting-Guide
- Hailuo: https://hailuoai.video/pages/blog/camera-movement-prompt-cheatsheet
- Sora: https://developers.openai.com/cookbook/examples/sora/sora2_prompting_guide (archived), https://techcrunch.com/2026/03/24/openais-sora-was-the-creepiest-app-on-your-phone-now-its-shutting-down/
- Suno: https://suno.com/blog/introducing-v6 , https://suno.com/release-notes , https://blakecrosley.com/guides/suno (3rd)
- ElevenLabs Music: https://elevenlabs.io/docs/overview/capabilities/music/best-practices
- ElevenLabs TTS: https://elevenlabs.io/docs/best-practices/prompting/eleven-v3
- Udio status: https://elevenlabs.io/blog/udio-alternatives (competitor, biased)
