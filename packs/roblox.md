---
id: roblox
kind: domain
name: Roblox Studio and Luau
triggers: [roblox!, luau!, rojo!, obby!, tycoon!, robux!, gamepass!, leaderstats!, humanoid!, remoteevent!, remoteevents!, remotefunction!, datastore!, tweenservice!, modulescript!, localscript!, serverscriptservice!, replicatedstorage!, startergui!, proximityprompt!, simulator, sword, tool, pets, rebirth, rebirths, checkpoint, checkpoints, studs, exploiters, exploit, lobby, "roblox studio", "game pass", "data store", "kill brick", "local script", "server script", "dev product"]
apps: [com.roblox.robloxstudio]
---
# Roblox Studio and Luau

## Vibe dictionary
- "sword feels bad" / "make the sword feel good" / "make it feel like a real game" -> hit-stop, a hit flash on the target, knockback, a punchy hit sound, a swing that reads clearly, a small camera shake
- "nothing happens when I hit" / "hits don't register" / "hits randomly" -> hits that register reliably during the swing, once per target per swing, checked on the server
- "laggy" / "delayed" -> instant feedback on the player's own screen, the server confirming, nothing waiting on a round trip
- "exploiters" / "people are cheating" -> the server decides damage, currency and rewards, never trusting the client
- "data doesn't save" / "coins reset" / "lost my stuff" -> progress that saves reliably on leave and on shutdown, and loads back
- "door snaps open" / "moves weird" -> smooth eased motion instead of snapping
- "jump feels floaty" -> a heavier fall and a jump height that matches the level
- "obby feels unfair" -> checkpoints that save, clear kill parts, forgiving jumps
- "shop button doesn't work" -> the purchase completes and shows feedback, with a clear message when it fails
- "UI looks bad" / "gui is ugly" -> scales on every screen size, readable text, consistent style
- "make it feel like a real game" / "make it polished" -> sound on every action, feedback on every click, smooth transitions, a clear goal on screen
- "map looks empty" / "map looks bad" -> lighting and atmosphere, landmarks, paths that guide the player

## Prompt skeleton
Say what the player sees now and what they should feel, in game-feel words. For feel, offer the fitting tools as a menu. For bugs, give the symptom and ask the assistant to find the cause. Keep everything else about the tool or system.

## Check
Test it in Play mode, with two players when it's multiplayer, before you call it done.

## Anti-slop
- extra systems the user didn't ask for: leaderboards, shops, pets
- effects stacked on every hit

## Examples
### Sword feels bad
Said: the sword is so bad, when I hit the guy nothing happens, make it feel like a real game
Prompt: My sword hits feel like nothing happens. Make combat feel impactful, like a real game. Look at how the sword works now, then use the usual game-feel tools that fit: hit-stop, a hit flash on the target, knockback, a punchy hit sound, a small camera shake. Keep everything else about the sword as it is.

### Coins reset
Said: my coins reset every time I rejoin
Prompt: My coins reset every time I rejoin. Find the cause and make progress save and load reliably, including when the server shuts down. Test it in Studio by leaving and rejoining.
