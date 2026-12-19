---
id: game-dev
kind: domain
name: Game development
triggers: [game, games, player, jump, jumping, enemy, enemies, sprite, sprites, level, levels, platformer!, unity!, godot!, unreal!, gdscript!, hitbox!, hitboxes!, hurtbox!, collision, npc!, boss, physics, floaty!, camera, "camera follow", "lags behind", i-frames!, coyote time, knockback!, hit stop, "game feel", "feels floaty", controller, gamepad!, shader, tilemap!, spawn, respawn!, "frame rate", fps, combat, dash, camera shake, character controller, roguelike, multiplayer]
apps: [com.unity3d.unityeditor5.x, org.godotengine.godot, com.epicgames.unrealeditor]
---
# Game development

## Vibe dictionary
- "feels floaty" / "jump feels weird" -> coyote time, jump buffering, variable jump height, higher fall gravity multiplier, apex hang time
- "feels heavy" / "sluggish" -> acceleration and deceleration curves, input latency, turn-around speed, animation cancel windows
- "slippery" / "slides around" -> ground friction, deceleration, air control factor
- "doesn't feel punchy" / "hits feel weak" -> hit stop (freeze frames), screen shake, knockback, hit flash, impact particles, sound layering
- "unfair" / "cheap deaths" -> invincibility frames (i-frames), telegraphing, attack wind-up, hitbox vs hurtbox size
- "wasn't even touching it" / "hit me from too far" -> hurtbox larger than the sprite, hitbox vs hurtbox size, collision shape alignment, debug-draw the collision shapes
- "too hard" / "too easy" -> difficulty curve, enemy health and damage tuning, spawn rate, dynamic difficulty adjustment
- "laggy" / "stutters" -> frame time spikes, garbage collection allocations, fixed timestep, interpolation, object pooling
- "camera is annoying" / "camera lags behind" / "camera snaps" -> camera dead zone, look-ahead, smoothing (lerp/damping), camera bounds, screen-relative framing
- "walks through walls" / "falls through the floor" -> collision layers, continuous collision detection, tunneling, physics step rate
- "controls feel off" -> input buffering, dead zones, input mapping, rebindable controls
- "boring" / "repetitive" -> core loop, pacing, reward schedule, enemy variety, encounter design
- "looks flat" -> lighting, post-processing (bloom, color grading), parallax layers, juice (squash and stretch, particles)
- "dash feels bad" -> dash distance and duration, dash cooldown, i-frames on dash, momentum preservation
- "enemies are dumb" -> AI state machine, pathfinding (navmesh, A*), aggro range, behavior tree
- "level is confusing" -> level readability, landmarks, sightlines, leading lines, signposting
- "menu feels clunky" -> UI navigation with gamepad, focus states, input prompts, transition timing
- "loading takes forever" -> asset streaming, async loading, scene preloading
- "save is broken" -> save system serialization, save slots, checkpoint system
- "multiplayer is janky" -> client-side prediction, server reconciliation, interpolation buffer, tick rate
- "sounds cheap" -> audio mixing, randomized pitch variation, sound priority, spatial audio

## Prompt skeleton
- The mechanic or system, the engine and language if known (Unity C#, Godot GDScript, Unreal C++/Blueprints).
- What it does now vs what it should feel like, in tunable terms (values, timings in ms or frames).
- Which parameters to expose for tuning, with sensible starting values only when the user asked for numbers.
- How to verify: a play-test step the user can do in under a minute.

## Anti-slop
- Do not rewrite the whole controller when the user asked to tweak one feel.
- Do not add new mechanics (double jump, wall jump) the user did not mention.
- Do not hardcode magic numbers silently: name them as exposed parameters.

## Examples
### Floaty jump
Said: the jump feels super floaty, like he hangs in the air forever, fix it
Prompt: Make the player's jump feel tighter. Increase gravity on the way down (fall gravity multiplier), cut the jump short when the button is released early (variable jump height), and reduce apex hang time. Expose the multipliers in the inspector so I can tune them. Done when a tap gives a short hop and a hold gives a full jump that falls faster than it rises.

### Weak hits
Said: when I hit enemies it just doesn't feel like anything
Prompt: Add impact feedback to player hits on enemies: a brief hit stop, a short screen shake, a white hit flash on the enemy sprite, and small knockback. Keep the existing damage logic unchanged. Expose durations and intensities as parameters.
