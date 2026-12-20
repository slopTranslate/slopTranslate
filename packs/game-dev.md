---
id: game-dev
kind: domain
name: Game development (Unity, Godot, Unreal, web games)
triggers: [game, games, gameplay, player, jump, jumping, enemy, enemies, sprite, level, levels, boss, combat, attack, sword, dash, dodge, parry, camera, physics, collision, controller, spawn, respawn, platformer!, unity!, godot!, unreal!, gdscript!, phaser!, pixijs!, cinemachine!, hitbox!, hurtbox!, knockback!, i-frames!, tilemap!, npc!, roguelike!, metroidvania!, soulslike!, floaty!, juicy!, "coyote time", "hit stop", "screen shake", "game feel", "feels floaty", "feels heavy", "feels slippery", "no impact", "not fair", "frame rate", "character controller", "lags behind"]
apps: [com.unity3d.unityeditor5.x, com.unity3d.unityhub, org.godotengine.godot, com.epicgames.unrealeditor]
---
# Game development

## Vibe dictionary
- "knocked back" / "knockback" / "floaty" / "float" [knocked, knockback, knock, pushed] -> a short, strong knockback impulse, gravity that brings them back down, hit-stop on the hit
- "floaty" / "hangs in the air" / "jump feels weird" [default] -> faster fall than rise (fall gravity around 2x), variable jump height, a capped fall speed, a quicker rise to the apex
- "can't make the jump" / "jump doesn't work sometimes" -> coyote time, jump buffering
- "landing feels meh" / "no weight" -> landing squash, a dust puff, a landing sound
- "slippery" / "ice skating" -> faster acceleration and deceleration, more control in the air
- "stiff" / "robotic" -> a little acceleration and easing, anticipation before big moves
- "hits feel weak" / "no oomph" / "doesn't feel like anything" / "no impact" -> hit-stop, a hit flash on the target, knockback, a punchy hit sound, a small camera shake
- "punchy" / "impactful" / "juicy" [platformer, metroidvania, 2d, pixel] -> squash and stretch, crisp particles, a tight screen shake, snappy sound
- "punchy" / "impactful" / "juicy" [fps, shooter, gun, guns, 3d] -> recoil, muzzle flash, hit markers, a meaty impact sound, a short camera kick
- "punchy" / "impactful" / "juicy" [default] -> hit-stop, flash, knockback, sound and a little shake, picked to fit the game
- "unfair" / "I wasn't even touching him" / "cheap deaths" -> hitboxes and hurtboxes that match what you see, generous player hurtbox, a clear wind-up before enemy attacks
- "combat is boring" / "button mashing" -> readable enemy tells, risk and reward, a reason to dodge or block
- "flat" / "satisfying" / "not satisfying" [pickup, pick, coin, coins, collect, collecting, loot, item, items, reward] -> a bright pickup sound, a small pop or scale punch, a little particle burst, the counter ticking up
- "dash feels weak" -> a burst of speed, a short window of invulnerability, a trail, a whoosh
- "camera is annoying" / "camera is janky" -> camera smoothing, look-ahead in the direction of travel, a dead zone, no jitter
- "controls feel bad" / "unresponsive" -> instant input response, input buffering, no input lost during animations
- "feels slow" / "boring pacing" -> shorter downtime, faster restarts, rewards spaced closer
- "cinematic" / "epic" -> slow-motion on key moments, camera framing for drama, music that swells at the right beat
- "cozy" / "chill" -> soft palette, gentle sounds, no fail pressure, small satisfying loops
- "laggy" / "stutters" / "low fps" -> steady frame pacing, find what costs the frame by profiling first
- "enemies are dumb" -> enemies that react to the player, telegraphed attacks, variety in behavior
- "UI is ugly" / "menus look bad" -> clear readable HUD, consistent style, feedback on every button

## Prompt skeleton
Game feel is a menu. Say what the player feels now and what they should feel, then offer the tools that fit and let the agent choose. Bugs get the symptom and when it happens. Keep everything else about the mechanic as it is.

## Check
Playtest it and tell me how it feels before you call it done.

## Anti-slop
- screen shake on everything
- particles and sounds the user never asked for
- slow-motion as a default effect

## Examples
### Weak hits
Said: when I hit the enemies it doesn't feel like anything, there's no oomph
Prompt: Hitting enemies feels like nothing. Make hits feel impactful with the game-feel tools that fit: hit-stop, a hit flash on the enemy, knockback, a punchy hit sound, a small camera shake. Keep the combat rules as they are and play-test it.

### Floaty jump
Said: the jump feels super floaty, he just hangs up there forever
Prompt: The jump feels floaty and the player hangs at the top too long. Make it feel snappy and weighty, with a faster fall than rise and a jump height the player can control. Change only the jump, then play-test it.
