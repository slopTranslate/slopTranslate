---
id: roblox
kind: domain
name: Roblox Studio and Luau
triggers: [roblox!, luau!, rojo!, obby!, tycoon!, robux!, gamepass!, leaderstats!, humanoid!, remoteevent!, remoteevents!, remotefunction!, datastore!, tweenservice!, modulescript!, localscript!, serverscriptservice!, replicatedstorage!, startergui!, proximityprompt!, simulator, sword, tool, pets, rebirth, rebirths, checkpoint, checkpoints, studs, exploiters, exploit, lobby, "roblox studio", "game pass", "data store", "kill brick", "local script", "server script", "dev product"]
apps: [com.roblox.robloxstudio]
---
# Roblox Studio and Luau

## Vibe dictionary
- "sword feels bad" / "make the sword feel good" / "make it feel good" -> swing animation through the Animator, active hit window, client hit feedback (hit stop via AnimationTrack:AdjustSpeed(0) for ~0.06 s, Highlight flash, ParticleEmitter:Emit, hit sound with random PlaybackSpeed), small knockback
- "hits don't register" / "sword hits randomly" / "hits through walls" -> spatial-query hit detection (workspace:GetPartBoundsInBox or Blockcast during the active window) instead of Touched, per-swing hit list, server-side range and cooldown check
- "like a real game" / "make it pro" -> polish the named mechanic only: animation, sound, VFX, camera feedback
- "only I can see it" / "other players don't see it" -> client/server split: LocalScript changes stay local, server Script changes replicate, RemoteEvent:FireServer from client to server
- "exploiters" / "hackers" / "people cheat" -> server authority, validate every RemoteEvent argument on the server (type, distance, cooldown), rate-limit remotes, never accept damage values from the client
- "button doesn't do anything" / "gui button doesn't work" -> LocalScript under the ScreenGui, TextButton.Activated, RemoteEvent for anything that changes game state
- "data doesn't save" / "coins reset" / "save my stuff" -> DataStoreService in a server Script, pcall with retry, UpdateAsync, save on PlayerRemoving and game:BindToClose, session locking (ProfileStore), Studio API access (Game Settings > Security)
- "leaderboard" / "show coins" -> leaderstats Folder under the Player with IntValue children, created in Players.PlayerAdded
- "global leaderboard" -> OrderedDataStore with GetSortedAsync, refreshed on a timer
- "animate the door" / "make it move smooth" -> TweenService:Create with TweenInfo (duration, EasingStyle.Quad or Back, EasingDirection.Out), PivotTo or a tweened CFrame for models
- "faster" / "jump higher" / "run speed" -> Humanoid.WalkSpeed (default 16), Humanoid.JumpPower (default 50) or JumpHeight (7.2), Workspace.Gravity (default 196.2)
- "sprint" -> ContextActionService:BindAction on Shift in a LocalScript, WalkSpeed change, FieldOfView tween (from 70)
- "jump feels floaty" -> higher Workspace.Gravity or extra downward velocity while falling, JumpHeight tuned to match
- "camera shake" / "screen shake" -> client-side shake via Humanoid.CameraOffset or camera CFrame offset in RenderStepped, decaying over 0.1-0.3 s
- "first person" / "shift lock" -> Player.CameraMode LockFirstPerson, CameraMaxZoomDistance, MouseBehavior LockCenter
- "game is laggy" / "lags with lots of players" -> MicroProfiler (Ctrl+F6) and Developer Console (F9) first, disconnect unused connections, task.wait instead of wait(), fewer unanchored parts, StreamingEnabled
- "gets laggier over time" / "memory leak" -> undisconnected connections, Destroy on cleanup, Trove or Maid cleanup pattern, Debris:AddItem for temporary parts
- "parts fling" / "physics is glitchy" -> network ownership (SetNetworkOwner(nil) for server physics), anchoring, collision groups (PhysicsService), CanCollide/CanTouch/CanQuery
- "players fling each other" -> collision group where characters don't collide with each other
- "kill brick" / "lava" -> Touched with Humanoid check and debounce, Humanoid.Health = 0
- "checkpoints" -> SpawnLocation per stage or a saved stage number, Player.RespawnLocation
- "obby" -> stages with checkpoints, kill bricks, moving platforms (TweenService or PrismaticConstraint), stage counter in leaderstats
- "tycoon" -> per-player plot ownership, droppers, conveyor (AssemblyLinearVelocity), collector, purchase buttons gated by cash
- "simulator" -> click-to-earn loop, currency in leaderstats, upgrades and rebirths, zones gated by currency
- "pets follow me" -> client-side follow (AlignPosition and AlignOrientation, or CFrame lerp in RenderStepped), ownership stored on the server
- "sell stuff for robux" / "game pass" / "shop" -> MarketplaceService: UserOwnsGamePassAsync and PromptGamePassPurchase for passes, ProcessReceipt returning PurchaseGranted for developer products
- "ui is tiny on phone" / "ui looks bad on mobile" -> UDim2 Scale instead of Offset, UIAspectRatioConstraint, UIScale, TextScaled with UITextSizeConstraint
- "ui looks cheap" -> UICorner, UIStroke, UIGradient, UIPadding, open/close tween (0.15-0.25 s, Back Out)
- "mobile controls" -> ContextActionService touch buttons, UserInputService.TouchEnabled
- "npc chases me" / "zombies" -> PathfindingService:CreatePath with ComputeAsync, recompute on a timer, Humanoid:MoveTo, aggro range
- "press e to" / "interact" -> ProximityPrompt with Triggered handled on the server
- "teleport" -> PivotTo on the character within a place, TeleportService between places
- "messy scripts" / "organize the code" -> ModuleScripts (shared in ReplicatedStorage, server-only in ServerScriptService), one entry Script and one LocalScript
- "round system" / "lobby" -> server round loop (intermission, round, cleanup), round state replicated through ReplicatedStorage values or attributes
- "day night cycle" -> Lighting.ClockTime advanced on the server
- "sounds" -> Sound objects with SoundGroups, random PlaybackSpeed (0.9-1.1)
- "modern code" / "old code" -> task.wait, task.spawn, task.delay, Animator:LoadAnimation, typed Luau (--!strict) where the project uses it

## Prompt skeleton
- The mechanic in Roblox terms (Tool, Humanoid, part, ScreenGui) and what is wrong vs wanted.
- Client/server split: what runs in a server Script (ServerScriptService), what in a LocalScript (StarterPlayerScripts, StarterGui or the Tool), the RemoteEvent between them (ReplicatedStorage), and that the server validates.
- The services and APIs to use; tunables as attributes or a config ModuleScript.
- Test in Studio: Play, or Test > Clients and Servers with 2 players when replication matters.

## Anti-slop
- Polish only the named mechanic: no shops, pets, data saving or new systems unless asked.
- Current APIs only: task.wait/task.spawn not wait/spawn, Animator:LoadAnimation not Humanoid:LoadAnimation, spatial queries not Region3.
- Don't invent script or object names; say "the sword Tool's scripts" and let the agent find them.

## Examples
### Door snaps open
Said: the door just teleports open, make it smooth
Prompt: The door snaps open instantly. Tween it open with TweenService on the server (TweenInfo about 0.6 s, EasingStyle.Quad, EasingDirection.Out), rotating around its hinge with a tweened CFrame, and tween it closed the same way. Keep the current trigger. Done when the door swings open smoothly for every player in a 2-player local test.

### Coins reset
Said: bro the coins don't save when I leave, fix it
Prompt: Coins reset when a player leaves and rejoins. Save them with DataStoreService in a server Script: load in PlayerAdded, save in PlayerRemoving and game:BindToClose, wrap each call in pcall with a retry, and use UpdateAsync. Enable Studio Access to API Services (Game Settings > Security) to test. Change only the saving. Done when coins survive a leave and rejoin.
