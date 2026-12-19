---
id: game-dev
kind: domain
name: Game development (Unity, Godot, Unreal, web games)
triggers: [game, games, gameplay, player, jump, jumping, enemy, enemies, sprite, level, levels, boss, combat, attack, sword, dash, dodge, parry, camera, physics, collision, controller, spawn, respawn, platformer!, unity!, godot!, unreal!, gdscript!, phaser!, pixijs!, cinemachine!, hitbox!, hurtbox!, knockback!, i-frames!, tilemap!, npc!, roguelike!, metroidvania!, soulslike!, floaty!, juicy!, "coyote time", "hit stop", "screen shake", "game feel", "feels floaty", "feels heavy", "feels slippery", "no impact", "not fair", "frame rate", "character controller", "lags behind"]
apps: [com.unity3d.unityeditor5.x, com.unity3d.unityhub, org.godotengine.godot, com.epicgames.unrealeditor]
---
# Game development

## Vibe dictionary
- "floaty" / "hangs in the air" / "jump feels weird" -> fall gravity multiplier (1.5-2.5x), variable jump height (jump cut, ~0.5x velocity on release), max fall speed, time to apex (0.3-0.45 s)
- "jump doesn't register" / "fell off the ledge but I pressed jump" -> coyote time (0.1 s), jump buffering (0.1 s), read input every frame and consume it in the physics step
- "short hops and full jumps" -> variable jump height, jump cut multiplier
- "hang at the top" -> apex hang (about half gravity near apex while jump is held)
- "heavy" / "sluggish" -> acceleration and deceleration curves, time to max speed (0.05-0.15 s snappy), input latency, animation lock
- "slippery" / "icy" / "slides around" -> deceleration higher than acceleration, ground friction, turn-around acceleration
- "stiff" / "robotic" -> acceleration ramp instead of instant velocity, ease-out on movement, stick dead zone
- "air control is weird" -> air control multiplier (0.5-0.8 of ground acceleration)
- "tight" / "snappy controls" / "responsive" -> same-frame input response, short input buffer, cancelable recovery
- "caught on corners" -> corner correction (nudge a few pixels around ledges and ceilings)
- "dash feels weak" -> fixed-speed dash with set duration (about 0.15 s), brief freeze at dash start, end-dash speed carry, dash cooldown
- "landing feels meh" / "no weight" -> landing squash and stretch (visual only), dust particles, landing sound, tiny camera shake
- "no impact" / "hits feel weak" / "no oomph" -> hit stop (2-6 frames light, up to 12 heavy), hit flash (1-3 frames), knockback impulse, screen shake, layered hit sound with pitch variation
- "make it juicy" / "more satisfying" -> juice: layered feedback per action (sound, particles, squash and stretch, tweened easing, shake), one global intensity scale
- "screen shake" -> trauma-based shake (trauma 0-1, offset scales with trauma squared, decays over 0.1-0.3 s), directional shake, reduce-shake option
- "slow-mo on kill" -> time scale dip (0.1-0.3 for 0.1-0.4 s), unscaled time for UI
- "unfair" / "I wasn't even touching him" / "hit me from too far" -> hitbox vs hurtbox alignment, hurtbox no larger than the sprite, active frames only, debug-draw collision shapes
- "cheap deaths" / "can't dodge" -> invincibility frames (i-frames) on dodge, attack telegraphing (0.3-0.8 s wind-up), punish window
- "attacks feel clunky" / "can't cancel" -> startup, active and recovery frames, cancel windows, input buffering during recovery
- "can't tell what the enemy will do" -> telegraphing, readable wind-up with visual and audio cue
- "enemies are dumb" -> state machine (patrol, chase, attack, search), behavior tree for layered logic, perception (sight cone plus line-of-sight raycast), reaction delay (0.2-0.5 s)
- "enemies get stuck" -> navmesh pathfinding, repath on a timer, local avoidance
- "enemies all attack at once" -> attack tokens (2-3 attackers), circling at ring distance
- "camera is annoying" / "camera lags behind" / "camera snaps" -> camera dead zone and soft zone, frame-rate independent damping (smooth time 0.1-0.3 s), camera bounds
- "can't see what's coming" -> camera look-ahead in movement direction (1-2 character widths, smoothed)
- "camera jitters" -> camera update after physics (LateUpdate), rigidbody interpolation, pixel snapping for pixel art
- "different on my laptop" / "faster at high fps" -> frame-rate independence, fixed timestep for physics, delta time everywhere else
- "walks through walls" / "falls through the floor" -> collision layers, continuous collision detection, tunneling
- "lags with lots of bullets" / "stutters" -> object pooling, GC allocation spikes, profile first (16.6 ms frame budget at 60 fps)
- "fps is low" -> profiler first, draw calls and batching, overdraw, LOD and culling
- "too hard" / "too easy" -> difficulty curve, data-driven enemy health and damage, death heatmap per room
- "boring" / "repetitive" -> core loop, pacing (tension and rest beats), enemy variety, reward schedule
- "level is confusing" -> landmarks, sightlines, leading lines, critical path
- "progression feels flat" -> XP curve, unlocking new verbs not only bigger numbers
- "loot" -> weighted loot table, rarity tiers, pity timer
- "tweak without recompiling" -> data-driven tunables (ScriptableObject, Godot Resource, DataAsset), runtime debug panel
- "multiplayer is laggy" / "rubber-banding" -> client-side prediction, server reconciliation, entity interpolation (~100 ms buffer)
- "hits don't register online" -> lag compensation (server-side rewind, capped near 200 ms)
- "menu is bad with controller" -> focus navigation, default selected element, device-aware button prompts
- "sound feels flat" -> layered sound (transient, body, tail), pitch and round-robin variation, ducking

## Prompt skeleton
- Engine, version and language when known (Unity 6 C#, Godot 4 GDScript, UE5 C++ or Blueprints, Phaser + TypeScript); the script or scene if named.
- Current feel vs wanted feel, then the named techniques that get there.
- Tuning values exposed in the inspector or a data asset with units; starting values only for the techniques you named.
- Frame-rate independent: physics in the fixed step, input read every frame.
- A play-test check the user can do in under a minute (debug overlay of velocity, grounded and timers when useful).

## Anti-slop
- Change the one feel asked about; no controller rewrite, no new mechanics (double jump, wall jump) or new architecture.
- No magic numbers buried in code: every tunable is an exposed field.
- State the engine API generation if known (Godot 4 `CharacterBody2D`, Unity 6 `linearVelocity`); otherwise don't guess one.

## Examples
### Weak dash
Said: the dash feels kinda weak, like it doesn't go anywhere
Prompt: The dash feels weak. Make it a fixed-speed burst with a set duration (start at 0.15 s), a brief freeze frame when it starts, and carry some speed out of the end. Expose speed, duration and cooldown in the inspector. Change only the dash. Done when a dash covers a clear, repeatable distance in a play-test.

### Slippery controls
Said: the guy slides around like he's on ice
Prompt: Player movement feels slippery. Make deceleration higher than acceleration, add a stronger turn-around acceleration when input opposes velocity, and expose acceleration, deceleration and max speed with units. Keep the rest of the controller as it is. Done when the player stops within a short, predictable distance after releasing the stick.
