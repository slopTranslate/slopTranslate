# slop eval: all-cases.jsonl

Run 2026-12-20 (UTC). Median engine 1.14 ms.

- `gpt-oss-120b (low)`: 92 ok, 1 errors, median 168 chars, first token 385 ms, total 393 ms (412 ms incl. guard retries, p90 1965), guard failed on first pass 7/92, after one retry 1/92

## 1. rp01

> Hello. So here's what I want. I want an app that, like, it looks cool.

`general` / `chat` / kind `tweak`

**gpt-oss-120b (low)** (57 chars, 685/721 ms):

```text
Hello. Here’s what I want. I want an app that looks cool.
```

## 2. rp02

> I mean, it's working. I'm texting you using that. So, yeah.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (47 chars, 1031/1031 ms):

```text
It's working. I'm texting you using that. Yeah.
```

## 3. rp03

> I would like a really great design. This part is testing, so don't pay attention after. So yeah.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (87 chars, 1327/1340 ms):

```text
I would like a really great design. This part is testing, so don't pay attention after.
```

## 4. rp04

> Okay, let's go with Inky.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (19 chars, 1390/1390 ms):

```text
Let's go with Inky.
```

## 5. rp05

> And also, I have another question. Is the prompting working based on the area that I'm communicating with? And does our AI look at recent stuff or how do we determine what's the user's use case and how can he make it better? And do we only improve and add stuff or do we also improve the total prompt? Because improving the grammar and making it clear to understand would also actually be a great function, don't you think?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (366 chars, 1579/1599 ms):

```text
I have another question. Is the prompting working based on the area I'm communicating with? Does our AI look at recent data, or how do we determine the user's use case and how can he make it better? Do we only improve and add stuff, or also improve the total prompt? Improving the grammar and making it clear to understand would be a great function, don't you think?
```

## 6. rp06

> Never mind. I just used our app and I think it did exactly that.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (64 chars, 385/385 ms):

```text
Never mind. I just used our app and I think it did exactly that.
```

## 7. rp07

> The other stuff already committed to GitHub, okay? And my question, uh, I want the design, you know, uh, looking similar to Whisper Flow, like minimalistic, clean, uh, and the UI of the Swift, uh, swift, uh, understandable and great and valuable as well. Okay? Um, And the process of how we understand the, whether the use, what do you say? The process, how we understand the user, like what it's doing. We need to make it really good. Like, maybe the folder there and I don't know, but somehow we need to make it really good, right? So, yeah, let's figure that out. Or do you think we're at best right now?

`native-ui` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (309 chars, 341/344 ms, guard retry 304 ms):

```text
The other stuff is already committed to GitHub. I want the design to look similar to Whisper Flow—minimalistic, clean, with a Swift UI that’s understandable, great, and valuable. We need to make the process of understanding the user really good. Let's figure that out. Or do you think we're at best right now?
```

Guard (first pass): Meaning changed: they asked a question, so it must stay a question. Keep their question in their words, with its question mark.
After retry: ok

## 8. rp08

> Just FYI, I'm using the, uh, our app, so here's the, here's the problem. I think it's too detailed. I don't think it understands the modern models well enough, and in result, the prompting isn't looking very good.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (189 chars, 318/324 ms):

```text
FYI, I'm using our app, so here's the problem. I think it's too detailed. I don't think it understands the modern models well enough, and as a result, the prompting isn't looking very good.
```

## 9. rp09

> Test number 123.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (15 chars, 0/0 ms):

```text
Test number 123
```

## 10. rp10

> Okay, and where do I access the settings of the app from?

`native-ui` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (47 chars, 322/322 ms):

```text
Where do I access the settings of the app from?
```

## 11. rp11

> Okay, and how are we doing in terms of cost? Uh, I know we are using uh, web provider. I know it's fast, but how viable is it? Yeah, because so far testing, it was like, what, ¢25? I mean, it was free credits, but nevertheless, let's check that out, right?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** FAILED: request failed: io: No route to host (os error 65)

## 12. rp12

> And also my question, which API kids does our app work with? Um, yep. does with work with popular grok or something like that.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (110 chars, 347/347 ms):

```text
And also my question, which API does our app work with? Does it work with popular Grok or something like that?
```

## 13. rp13

> Oh, so, uh, we shouldn't be worrying much about cost. Also, GPTOS has 1200000000 parameters. Is it the best model? Like the cerebrus offer better priced and better model?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (154 chars, 288/295 ms):

```text
We shouldn't be worrying much about cost. GPTOS has 1200000000 parameters. Is it the best model? Does the cerebrus offer a better priced and better model?
```

## 14. rp14

> Should we add a couple of other options as well?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (48 chars, 562/563 ms):

```text
Should we add a couple of other options as well?
```

## 15. rp15

> And here's the thing. When I'm speaking, the box is getting too big. We need to keep it minimal whilst good, you know, whilst looking good, like, um, yeah, right now it's, I feel like it's good, but it's getting a bit too big, maybe a bit smaller, better.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (213 chars, 442/457 ms):

```text
And here's the thing. When I'm speaking, the box is getting too big. We need to keep it minimal whilst good, whilst looking good. I feel like it's good, but it's getting a bit too big, maybe a bit smaller, better.
```

## 16. rp16

> And yeah, I think we're done, right? If we're happy with it. Are we done?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (56 chars, 696/1105 ms):

```text
I think we're done. If we're happy with it. Are we done?
```

## 17. rp17

> Don't make it public yet. Yeah, so... Just report to me where we are at and what's the end, of course?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (90 chars, 270/273 ms):

```text
Don't make it public yet. Just report to me where we are at and what's the end, of course?
```

## 18. rp18

> Okay, so I want you to make a really good Design.

`general` / `coding-agent` / kind `build`

**gpt-oss-120b (low)** (40 chars, 288/288 ms):

```text
I want you to make a really good Design.
```

## 19. rp19

> Made the design really nice, make it feel premium and with some cool animations.

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (207 chars, 857/857 ms):

```text
Made the design really nice, make it feel premium and with some cool animations.

Design levers: restraint with generous whitespace and a single accent, plus a signature motion that responds to user actions.
```

## 20. rp20

> I have a question. Why do slop translate ask for my? Uh, access to my files because I don't think people are going to be very keen on if our app is asking for file access, you know?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (144 chars, 930/930 ms):

```text
I have a question. Why does Slop Translate ask for access to my files? I don't think people will be very keen on our app asking for file access.
```

## 21. rp21

> I don't think people are going to be happy when they see that. We are asking for access.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (88 chars, 504/506 ms):

```text
I don't think people are going to be happy when they see that. We are asking for access.
```

## 22. rp22

> I can make a really nice website. I want the animations to look cool.

`web-design` / `coding-agent` / kind `build`

**gpt-oss-120b (low)** (293 chars, 282/291 ms):

```text
I can make a really nice website. I want the animations to look cool.

One signature moment instead of effects everywhere, a scroll‑told story, shared‑element transitions between states, motion that answers an action. Check it in the browser at phone and desktop width before you call it done.
```

## 23. rp23

> Okay, so test one, two, three.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (30 chars, 0/0 ms):

```text
Okay, so test one, two, three.
```

## 24. rp24

> Can you start the app?

`native-ui` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (22 chars, 2796/2796 ms):

```text
Can you start the app?
```

## 25. rp25

> Hey, so, I want a website where a really cool design, but I don't want it to look like a ice slope.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (90 chars, 310/314 ms):

```text
I want a website with a really cool design, but I don't want it to look like an ice slope.
```

## 26. rp26

> I want our website that looks really nice, but I don't want to look like AI slop.

`web-design` / `coding-agent` / kind `redesign`

**gpt-oss-120b (low)** (249 chars, 388/396 ms):

```text
I want our website that looks really nice, but I don’t want to look like AI slop.  
Custom gradients, unique card shapes, subtle animations, and tailored typography options. Check it in the browser at phone and desktop width before you call it done.
```

## 27. rp27

> I don't know. I gonna be honest. Right now, I'm using it. I want it to be better. Like the prompt machine, somewhat I think it should be better. I don't know. Let's think how we can make it better, yeah?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (192 chars, 345/347 ms):

```text
I don't know. I'm going to be honest. Right now I'm using it. I want it to be better. Like the prompt machine, I think it should be better. I don't know. Let's think how we can make it better.
```

## 28. rp28

> Okay, when I say swarm, we start mega cooking, right? I want you to send so many parallel agents. I want you to make this app perfect, make it masterpiece.

`agents` / `coding-agent` / kind `agent`

**gpt-oss-120b (low)** (217 chars, 384/384 ms):

```text
When I say swarm, we start mega cooking, right? I want you to send so many parallel agents. I want you to make this app perfect, make it masterpiece.

Parallel subagents for independent parts, each with its own owner.
```

## 29. rp29

> Okay, now, I think the final thing we want to do is that we want the website to look maximum well factor, because currently you're having just a nice website that does the job isn't good enough. We will maximum more factor, like more transitions, make it look really cool, right? Make it look amazing.

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (163 chars, 19322/19357 ms, guard retry 251 ms):

```text
We don’t want just a nice website that does the job; we want the website to have maximum wow factor, with more transitions, making it look really cool and amazing.
```

Guard (first pass): Meaning changed: they said "not" (or "don't", "never") and the negation is gone. Keep it.
After retry: ok

## 30. rp30

> And maybe make the animation. I like the prompts that we are giving and how it's converting, but I think we can find a way to do it better. Can you find and make it better?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (167 chars, 301/302 ms):

```text
And maybe make the animation. I like the prompts we are giving and how it's converting, but I think we can find a way to do it better. Can you find and make it better?
```

## 31. rp31

> Uh, once you lock in decision, do it.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (33 chars, 352/353 ms):

```text
Once you lock in decision, do it.
```

## 32. rp32

> One, two, three.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (7 chars, 0/0 ms):

```text
1, 2, 3
```

## 33. rp33

> Yo, chat, what are we doing?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (18 chars, 1030/1047 ms):

```text
What are we doing?
```

## 34. rp34

> Brother, this shit is working super slow. Like the dictation, I don't know, the speed, what did we change? But it seems so slow.

`general` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (79 chars, 370/384 ms):

```text
Brother, this shit is working super slow. What did we change? It seems so slow.
```

## 35. rp35

> So let me get this straight, uh, right now the processing of what happened, it, uh, Like, it wasn't at all, right? It was straight up. uh, or what dictation, right?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (121 chars, 11444/11450 ms):

```text
So let me get this straight: the processing of what happened wasn’t at all, right? It was straight up, or what dictation?
```

## 36. rp36

> Okay, so right now I can't use it anymore, but now it's still like, you can feel the taxes at being edited by, how is it happening then?

`general` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (109 chars, 427/444 ms):

```text
I can't use it anymore, but now it's still like you can feel the text being edited. How is it happening then?
```

## 37. rp37

> Okay, here's my question now, right? Are we ensuring that whenever like a person speaks, their intention is given in the prompt, wherever it's needed, just grammar is improved, wherever it's needed that. Details are improved. It improves those.

`general` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (151 chars, 429/429 ms):

```text
Are we ensuring that whenever a person speaks, their intention is given in the prompt, wherever it's needed, and that grammar and details are improved?
```

## 38. cheap hero, like Linear

> ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place

`web-design` / `coding-agent` / kind `redesign`

**gpt-oss-120b (low)** (393 chars, 736/736 ms):

```text
The hero section looks cheap. Make it feel more premium, more like linear, and the buttons are all over the place. Options: add restraint with generous whitespace and a single accent, use a dark dense hairline layout with precise small type, and establish a clear button hierarchy with shared sizes aligned to a grid. Check it in the browser at phone and desktop width before you call it done.
```

## 39. AI slop landing

> make the landing page not look like AI slop, it looks so generic

`web-design` / `coding-agent` / kind `redesign`

**gpt-oss-120b (low)** (295 chars, 311/320 ms):

```text
Make the landing page not look like AI slop; it looks so generic.  
Design options: use a unique color palette, custom illustrations, varied card shapes, asymmetrical layouts, and subtle motion instead of default fades. Check it in the browser at phone and desktop width before you call it done.
```

## 40. from scratch

> build me a landing page for my coffee subscription thing

`web-design` / `coding-agent` / kind `build`

**gpt-oss-120b (low)** (133 chars, 290/291 ms):

```text
Build me a landing page for my coffee subscription thing. Check it in the browser at phone and desktop width before you call it done.
```

## 41. make it pop (2 words)

> make it pop

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (188 chars, 727/728 ms):

```text
make it pop. One strong focal point, higher contrast, a single accent on the main action, bolder type hierarchy. Check it in the browser at phone and desktop width before you call it done.
```

## 42. janky scroll

> the cards when you scroll they like jump in weird and it feels janky, can you make it smoother, um, not too much though

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (267 chars, 288/294 ms):

```text
The cards when you scroll jump in weird and it feels janky, can you make it smoother, not too much though. Smooth motion that answers an action, eased transitions, nothing jumping into place. Check it in the browser at phone and desktop width before you call it done.
```

## 43. phone broken

> on my phone the pricing page is totally broken, like the table goes off the screen and the text is tiny, fix that but don't touch desktop

`web-design, coding` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (317 chars, 337/349 ms):

```text
On my phone the pricing page is totally broken, the table goes off the screen and the text is tiny. Fix that but don’t touch desktop. Options: ensure no horizontal overflow, use readable type, thumb-sized tap targets, and a reflowing layout. Check it in the browser at phone and desktop width before you call it done.
```

## 44. changes mind mid-sentence

> make the navbar sticky and blurry, actually no not blurry, just solid black when you scroll down

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (149 chars, 4489/4489 ms, guard retry 270 ms):

```text
Make the navbar sticky and solid black, not blurry, when you scroll down. Check it in the browser at phone and desktop width before you call it done.
```

Guard (first pass): Meaning changed: they said "not" (or "don't", "never") and the negation is gone. Keep it.
After retry: ok

## 45. morph, portfolio

> when you click a project i want it to like morph into the page or something, make it feel fancy

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (209 chars, 1222/1376 ms):

```text
When you click a project I want it to morph into the page, make it feel fancy.  
Morph options: a project thumbnail that expands into its case study, a shared-element page transition, or continuous navigation.
```

## 46. web: cheap-looking hero

> ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place

`web-design` / `coding-agent` / kind `redesign`

**gpt-oss-120b (low)** (323 chars, 542/559 ms):

```text
The hero section looks cheap; make it feel more premium, more linear, and fix the buttons that are all over the place.  
Options: restraint with generous whitespace, one accent used sparingly, clear button hierarchy and alignment to a single grid. Check it in the browser at phone and desktop width before you call it done.
```

## 47. game: floaty jump

> um so the jump feels super floaty, like he just hangs up there forever, and the landing is kind of meh, fix it

`game-dev` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (312 chars, 366/366 ms):

```text
The jump feels super floaty, like it just hangs up there forever, and the landing is kind of meh. Fix it. Options: faster fall than rise, variable jump height, a capped fall speed, a quicker rise to the apex; landing squash, dust puff, landing sound. Playtest it and tell me how it feels before you call it done.
```

## 48. game: weak combat feel

> when I hit the enemies it doesn't feel like anything, there's no oomph, and sometimes I die and I'm like, that wasn't fair, I wasn't even touching him

`game-dev` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (344 chars, 383/411 ms, guard retry 1554 ms):

```text
When I hit the enemies it doesn't feel like anything, there's no oomph, and sometimes I die and I'm like, that wasn't fair, I wasn't even touching him. Add hit‑stop, a hit flash, knockback, a punchy sound, small camera shake, tighter hitboxes, a bigger hurtbox, and a clear wind‑up. Playtest it and tell me how it feels before you call it done.
```

Guard (first pass): Too long (86 words for 28 said). Their cleaned words plus at most one short sentence of options.
After retry: ok

## 49. game: camera, expand mode

> the camera is super annoying, it kinda lags behind and then snaps, and when you run right you can't see what's coming

`game-dev` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (288 chars, 274/292 ms):

```text
The camera is super annoying, it kinda lags behind and then snaps, and when you run right you can’t see what’s coming.

We can add camera smoothing, a look‑ahead in the direction of travel, a dead zone, and eliminate jitter.  
Playtest it and tell me how it feels before you call it done.
```

## 50. coding: login loop

> the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure

`coding` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (138 chars, 235/235 ms, guard retry 703 ms):

```text
The login thing is broken again; it logs me in and then sends me straight back to the login page. I think it's the cookie thing. Not sure.
```

Guard (first pass): Meaning changed: they asked a question, so it must stay a question. Keep their question in their words, with its question mark.
After retry: Meaning changed: they asked a question, so it must stay a question. Keep their question in their words, with its question mark.

## 51. coding: slow dashboard + selection

> this is so slow when there's a lot of orders, make it faster

`coding` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (208 chars, 32324/32335 ms):

```text
this is slow when there are many orders, make it faster. Performance options: batch load customers, join queries, add indexes. Run the failing case or the tests and show me the result before you call it done.
```

## 52. coding: flaky test, literal mode

> uh the checkout test is flaky it like passes and then fails, no wait, it fails only on CI, figure out why

`coding` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (94 chars, 377/377 ms):

```text
The checkout test is flaky; it passes and then fails. No, it fails only on CI. Figure out why.
```

## 53. image: cozy cafe wallpaper

> a cozy coffee shop like at night, rainy outside, kinda moody, warm lights, for my desktop wallpaper

`image-gen` / `image` / kind `build`

**gpt-oss-120b (low)** (188 chars, 1322/1322 ms):

```text
A cozy coffee shop at night with rain streaking the windows, warm interior lights casting a soft glow and creating a moody atmosphere, wide frame suitable for a desktop wallpaper --ar 16:9
```

## 54. image: product shot (chatgpt)

> make me a picture of my matcha can, like a clean product shot, on a pastel green background, kind of japanese minimal vibe, for instagram

`image-gen` / `chat` / kind `build`

**gpt-oss-120b (low)** (213 chars, 280/286 ms):

```text
make me a picture of my matcha can, a clean product shot on a pastel green background, Japanese minimal vibe, for Instagram

Image generation options: negative space, one subject, simple backdrop, limited palette.
```

## 55. video: drone city shot

> like a drone shot flying over tokyo at night, slow, neon everywhere, kinda blade runner, and then it goes down to a guy standing in the rain

`video-gen` / `video` / kind `build`

**gpt-oss-120b (low)** (234 chars, 399/413 ms):

```text
Aerial flyover of Tokyo at night, slow forward drift over neon‑lit streets and rain‑slick rooftops, then a descending crane move toward a man standing in the rain, neon signs reflected on wet surfaces, hazy glow, moody and futuristic.
```

## 56. music: lofi for studying

> make a chill lofi beat for studying, kinda sad but cozy, rain sounds maybe, no vocals

`music-gen` / `music` / kind `build`

**gpt-oss-120b (low)** (206 chars, 365/365 ms):

```text
lo-fi hip hop, laid-back swung drums, warm keys, vinyl crackle, mellow bass, minor key, sparse arrangement, soft piano, warm tape saturation, gentle brushed drums, room ambience, rain ambience, instrumental
```

## 57. writing: cold email (Spanish speech)

> escríbeme un email corto para un inversor, que no suene desesperado, le conocí en una conferencia la semana pasada y quiero enseñarle mi demo

`writing` / `chat` / kind `build`

**gpt-oss-120b (low)** (170 chars, 629/634 ms):

```text
Escribe un email breve para un inversor, sin que suene desesperado. Menciona que lo conociste en la conferencia de la semana pasada y que te gustaría presentarle tu demo.
```

## 58. writing: dictated note to a person

> hey um tell Sam that the demo is moved to Thursday at 3, and he should bring the new build, thanks

`writing` / `chat` / kind `message`

**gpt-oss-120b (low)** (80 chars, 384/385 ms):

```text
Hey Sam, the demo is moved to Thursday at 3. Please bring the new build. Thanks.
```

## 59. native: app UI like Wispr Flow (founder failure)

> make the app's UI minimal and clean like Wispr Flow, Swift style, clear, intuitive, conveys value

`native-ui` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (319 chars, 811/826 ms):

```text
Make the app's UI minimal and clean like Wispr Flow, Swift style, clear, intuitive, conveys value. Options: a tiny floating pill that appears while dictating, system font with SF Symbols, plain sentence‑case labels, primary action only. Run the app and look at the screen in light and dark mode before you call it done.
```

## 60. roblox: streamer sword

> yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad

`roblox` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (245 chars, 359/369 ms):

```text
The sword is so bad. When I hit the guy nothing happens. Make it feel like a real game, actually good. Hit-stop, a punchy hit sound, a swing that reads clearly, a small camera shake. Test it in Play mode with two players before you call it done.
```

## 61. web: make it pop (short)

> make it pop

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (189 chars, 401/403 ms):

```text
make it pop  
One strong focal point, higher contrast, a single accent on the main action, bolder type hierarchy. Check it in the browser at phone and desktop width before you call it done.
```

## 62. agent: streamer orchestration

> just make the app great, swarm, do subagents, your job is to execute the code, my job is to write slop prompts, be fast, I want to see what's going on

`agents` / `coding-agent` / kind `agent`

**gpt-oss-120b (low)** (166 chars, 345/345 ms):

```text
Make the app great, swarm subagents, execute the code, I will write prompts, be fast, keep me posted.  
Polish, speed, and bug fixes are the biggest wins to focus on.
```

## 63. web: not AI slop

> make the landing page not look like AI slop, it looks so generic

`web-design` / `coding-agent` / kind `redesign`

**gpt-oss-120b (low)** (278 chars, 347/370 ms):

```text
Make the landing page not look like AI slop; it looks so generic. Use a distinctive color palette, custom illustrations, varied card shapes, purposeful typography, and subtle motion that fits the brand. Check it in the browser at phone and desktop width before you call it done.
```

## 64. memory 1/2: coin pickup

> the coin pickup feels kinda flat, make it satisfying

`game-dev` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (115 chars, 294/294 ms):

```text
The coin pickup feels kinda flat, make it satisfying. Playtest it and tell me how it feels before you call it done.
```

## 65. memory 2/2: follow-up

> now make it bouncier

`game-dev` / `coding-agent` / kind `tweak` / follow-up

**gpt-oss-120b (low)** (83 chars, 12891/12891 ms):

```text
Now make it bouncier. Playtest it and tell me how it feels before you call it done.
```

## 66. question: why slow

> why is this so slow

`coding` / `coding-agent` / kind `question`

**gpt-oss-120b (low)** (20 chars, 357/358 ms):

```text
Why is this so slow?
```

## 67. web: smoother morph

> make the morph animation smoother

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (167 chars, 1120/1120 ms):

```text
Make the morph animation smoother. Smooth motion that answers an action, eased transitions. Check it in the browser at phone and desktop width before you call it done.
```

## 68. variety 1/3: fintech dashboard

> make it look premium and smooth, like morph or something

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (297 chars, 389/390 ms):

```text
Make it look premium and smooth, like morph.

Options: calm density with a quiet neutral palette and one trust color, precise alignment; instant feedback with quiet state transitions; a row expanding into its detail view. Check it in the browser at phone and desktop width before you call it done.
```

## 69. variety 2/3: game landing page

> make it look premium and smooth, like morph or something

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (190 chars, 880/880 ms):

```text
Make it look premium and smooth, like morph.

Cinematic key art, scroll‑scrubbed scenes, or a transforming emblem. Check it in the browser at phone and desktop width before you call it done.
```

## 70. variety 3/3: portfolio

> make it look premium and smooth, like morph or something

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (396 chars, 430/442 ms):

```text
Make it look premium and smooth, like morph.

Premium look: editorial typography with generous whitespace and restrained confident motion; smooth feel: page transitions, image reveals, cursor‑aware hover, eased scrolling; morph effect: a project thumbnail that grows into its case study with a shared‑element transition. Check it in the browser at phone and desktop width before you call it done.
```

## 71. web ref: pricing like Stripe

> the pricing page is kinda meh, can you make it feel more like stripe, like clean and trustworthy, and the three plans look exactly the same right now

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (277 chars, 410/410 ms):

```text
The pricing page is kind of meh. Can you make it feel more like Stripe, clean and trustworthy? The three plans look exactly the same right now. Layered depth, rich same-hue gradients, crisp typography. Check it in the browser at phone and desktop width before you call it done.
```

## 72. native ref: Apple settings

> the settings window looks so cluttered, make it feel like apple's own settings app, like native, just simple sections, idk

`native-ui` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (178 chars, 478/490 ms):

```text
Make the settings window feel like Apple’s own Settings app, with simple sections.

System font and text styles, SF Symbols, semantic colors, standard controls, platform spacing.
```

## 73. web ref: Notion docs, from scratch

> build me a docs site for my api, kinda notion style, clean, with a sidebar and search, nothing fancy

`native-ui` / `coding-agent` / kind `build`

**gpt-oss-120b (low)** (268 chars, 301/306 ms):

```text
Build me a docs site for my API, kind of Notion style, clean, with a sidebar and search, nothing fancy. Minimal UI options: a simple sidebar with plain labels and a single search field. Run the app and look at the screen in light and dark mode before you call it done.
```

## 74. game ref: Hollow Knight feel

> the movement feels kinda stiff, I want it more like hollow knight you know, tight and responsive, but the dash is fine leave the dash

`game-dev` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (249 chars, 358/358 ms):

```text
The movement feels stiff. I want it more like Hollow Knight: tight and responsive, but the dash is fine. Leave the dash.

A little acceleration and easing, anticipation before big moves.

Playtest it and tell me how it feels before you call it done.
```

## 75. image ref: Wes Anderson

> a little hotel lobby, wes anderson style, pastel pink, symmetrical, a bellboy standing in the middle, for a poster

`image-gen` / `image` / kind `build`

**gpt-oss-120b (low)** (227 chars, 282/389 ms):

```text
A pastel pink hotel lobby rendered in Wes Anderson style, with perfect symmetry and a bellboy standing centrally, soft lighting, tidy vintage furnishings, composition focused on the middle figure, suitable for a poster --ar 2:3
```

## 76. music ref: Daft Punk

> make a song that sounds kinda like daft punk, like french house, robot vocals, about driving at night, upbeat

`music-gen` / `music` / kind `build`

**gpt-oss-120b (low)** (102 chars, 377/377 ms):

```text
French house, upbeat, bright synths, vocoder robot vocals, crisp electronic production, driving groove
```

## 77. German: cold email to customer

> schreib mir eine kurze email an einen möglichen kunden, ein café in berlin, ich will ihnen meine bestell-app zeigen, nicht zu aufdringlich

`writing` / `chat` / kind `build`

**gpt-oss-120b (low)** (140 chars, 359/639 ms):

```text
Schreib mir eine kurze E‑Mail an einen möglichen Kunden, ein Café in Berlin, ich will ihnen meine Bestell‑App zeigen, nicht zu aufdringlich.
```

## 78. Russian: launch post

> напиши короткий пост в телеграм про запуск моего приложения, оно переводит голос в промпты, без пафоса

`writing` / `chat` / kind `build`

**gpt-oss-120b (low)** (102 chars, 384/384 ms):

```text
напиши короткий пост в телеграм про запуск моего приложения, оно переводит голос в промпты, без пафоса
```

## 79. French: reply to hard email

> écris une réponse à un client qui est fâché parce que sa commande est en retard de deux semaines, je veux m'excuser sans promettre une date

`writing` / `chat` / kind `build`

**gpt-oss-120b (low)** (140 chars, 343/359 ms):

```text
Écris une réponse à un client qui est fâché parce que sa commande est en retard de deux semaines, je veux m'excuser sans promettre une date.
```

## 80. feel tweak: button no oomph

> the signup button feels so flat when you click it, no oomph, make it more satisfying

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (239 chars, 366/366 ms):

```text
The signup button feels flat when you click it, no oomph; make it more satisfying. Options: layered surfaces, tinted shadows, a light edge highlight, subtle grain. Check it in the browser at phone and desktop width before you call it done.
```

## 81. real bug: modal doesn't close

> the modal doesn't close when you click outside anymore, it used to work, and escape does nothing too

`coding` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (235 chars, 461/532 ms):

```text
The modal doesn’t close when you click outside anymore; it used to work, and Escape does nothing too. Options: regression, find the change that broke it. Run the failing case or the tests and show me the result before you call it done.
```

## 82. mixed: floaty enemy + crash

> the enemies kinda float when they get knocked back, feels weird, and also the game crashes when two of them die at the same time

`game-dev` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (253 chars, 353/353 ms):

```text
The enemies float when they get knocked back, feels weird, and the game crashes when two of them die at the same time.  
Game-feel levers that fit: faster fall than rise, a capped fall speed. Playtest it and tell me how it feels before you call it done.
```

## 83. Tryhard: onboarding flow

> the onboarding is confusing, people drop off on the second step, make it way easier to get through

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (99 chars, 5634/5639 ms):

```text
The onboarding is confusing; people drop off on the second step. Make it way easier to get through.
```

## 84. web type: ecommerce product page

> make me a product page for my handmade candles, it needs to actually sell, right now it's just a photo and a price

`general` / `coding-agent` / kind `build`

**gpt-oss-120b (low)** (115 chars, 350/351 ms):

```text
Make me a product page for my handmade candles; it needs to actually sell. Right now it's just a photo and a price.
```

## 85. web type: dashboard overload

> the dashboard is way too much, like twenty charts and nobody knows what to look at, clean it up

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (204 chars, 845/845 ms):

```text
the dashboard is way too much, like twenty charts and nobody knows what to look at, clean it up

Minimal UI options: fewer elements, single alignment axis, one type family, each element earning its place.
```

## 86. writing: follow-up nobody replied

> write a follow up to that investor who didn't reply after a week, um, keep it short, not needy, mention we got our first ten paying users

`writing` / `chat` / kind `message`

**gpt-oss-120b (low)** (271 chars, 858/882 ms, guard retry 2017 ms):

```text
Subject: Quick update

Hi [Investor Name],

I hope you’re well. I wanted to let you know that we haven’t heard back yet and have just acquired our first ten paying users. I’d love to share more details when you have a moment.

Best regards,  
[Your Name]  
[Your Company]
```

Guard (first pass): Meaning changed: they said "not" (or "don't", "never") and the negation is gone. Keep it.
After retry: ok

## 87. writing: LinkedIn post hiring

> write a linkedin post that we're hiring our first engineer, but not cringe, no emojis everywhere, rust and swift

`writing, native-ui` / `chat` / kind `build`

**gpt-oss-120b (low)** (170 chars, 606/606 ms):

```text
Write a LinkedIn post that we're hiring our first engineer, but not cringe, no emojis everywhere, Rust and Swift.

Plain human wording, no buzzwords, no exclamation spam.
```

## 88. coding: CSV export timezone

> the csv export is wrong, the dates are all shifted by like a day for people in the US, fix it

`coding` / `coding-agent` / kind `fix`

**gpt-oss-120b (low)** (171 chars, 456/456 ms):

```text
the csv export is wrong, the dates are all shifted by a day for people in the US, fix it. Run the failing case or the tests and show me the result before you call it done.
```

## 89. coding: add dark mode toggle

> add a dark mode toggle in the header, it should remember what you picked

`web-design` / `coding-agent` / kind `tweak`

**gpt-oss-120b (low)** (149 chars, 3629/3629 ms):

```text
Add a dark mode toggle in the header; it should remember what you picked. Check it in the browser at phone and desktop width before you call it done.
```

## 90. video: product reveal

> a slow reveal of a black wireless headphone on a turntable, like an apple ad, soft light, then it lifts up and the camera goes around it

`video-gen` / `video` / kind `build`

**gpt-oss-120b (low)** (180 chars, 536/614 ms):

```text
Slow push-in reveal of a black wireless headphone on a turntable under soft ambient light, then a smooth upward crane lift as the camera arcs around the product, clean bright look.
```

## 91. image: app icon

> make me an app icon for a voice app, like a little microphone but not boring, kinda glassy, purple, it has to read at small sizes

`general` / `chat` / kind `build`

**gpt-oss-120b (low)** (132 chars, 824/824 ms):

```text
Make me an app icon for a voice app, like a little microphone but not boring, kind of glassy, purple; it has to read at small sizes.
```

## 92. video: tiktok hook

> a short vertical clip of coffee being poured in slow motion, then it cuts fast to someone smiling at their laptop, for a tiktok ad, like 8 seconds

`video-gen` / `video` / kind `build`

**gpt-oss-120b (low)** (299 chars, 355/370 ms, guard retry 383 ms):

```text
Vertical slow‑motion close‑up of coffee being poured from a kettle into a cup, gentle forward push, bright studio light highlighting the liquid flow; cut to a fast jump‑cut of a person smiling at their laptop, medium shot with a slight handheld tilt, ambient office lighting, upbeat TikTok ad style.
```

Guard (first pass): Don't add numbers nobody said ("50"). Use words, or leave it out.
After retry: ok

## 93. music: game boss theme

> epic boss fight music for my pixel game, chiptune but heavy, like it gets faster halfway, no lyrics

`music-gen, game-dev` / `music` / kind `build`

**gpt-oss-120b (low)** (69 chars, 329/331 ms):

```text
chiptune, epic, heavy synth, instrumental, gritty, accelerating tempo
```
