---
id: native-ui
kind: domain
name: Native app UI (macOS, iOS, SwiftUI, AppKit, Electron, Tauri)
triggers: [swift!, swiftui!, appkit!, uikit!, xcode!, macos!, ios!, electron!, tauri!, nspanel!, sf symbols, menubar, window, windows, sidebar, toolbar, popover, onboarding, settings, minimal, clean, intuitive, native, "menu bar", "menu bar app", "mac app", "desktop app", "native app", "ios app", "iphone app", "the app", "app's ui", "apps ui", "app ui", "settings window", "swift style", "like wispr flow", "like wispr", "like raycast", "like things", "feels like a web app"]
apps: [com.apple.dt.xcode]
---
# Native app UI

## Vibe dictionary
- "native" / "feels like a real mac app" / "swift style" -> system font and text styles, SF Symbols, semantic colors, standard controls, platform spacing
- "minimal" / "clean" -> fewer controls, one primary action per window, plain sentence-case labels, nothing decorative
- "like wispr flow" -> a tiny floating pill that appears only while you dictate, near-invisible at rest, live feedback while active
- "like raycast" -> keyboard-first command palette, instant results, dense list with clear selection, quiet dark surfaces
- "like linear" / "like things" / "like craft" -> calm, precise, fast; each with its own feel, so name the trait that matters here
- "premium" / "polished" [menu bar, menubar, utility, pill, overlay, hud, dictation] -> barely-there presence, crisp vibrancy, gentle appear and dismiss, perfect alignment to the menu bar
- "premium" / "polished" [editor, document, notes, writing, canvas, studio, design] -> content first, chrome that recedes, quiet toolbars, typography that reads like print
- "premium" / "polished" [default] -> restraint, platform materials, careful alignment, motion only where it explains a change
- "smooth" / "fluid" / "alive" [menu bar, menubar, utility, pill, overlay, hud, dictation] -> spring appear and dismiss, a live level meter, state changes that morph in place
- "smooth" / "fluid" / "alive" [default] -> spring animations, interruptible gestures, content that keeps its place across state changes
- "intuitive" / "clear" -> obvious primary action, progressive disclosure, labels that say what happens
- "conveys value" / "show what it does" -> the first screen shows the result the app produces, a one-line promise, a first run that ends in a win
- "onboarding" -> a few screens at most, permissions asked in context with the reason, a practice run
- "settings are confusing" -> grouped settings in the platform's style, sensible defaults, plain descriptions
- "dark mode looks off" -> semantic colors and materials, check both appearances
- "feels laggy" / "sluggish" -> instant feedback on every click and key, nothing blocking the interface while work runs
- "window feels weird" -> standard window behavior: resizing, remembering size and position, full screen if it fits
- "accessible" -> VoiceOver labels, Dynamic Type, full keyboard control, reduced motion respected

## Prompt skeleton
A short brief. Say which window or screen, the feel, and the platform conventions that should carry it. Translate any reference into its real traits. Keep the screens and behavior unless asked.

## Check
Run the app and look at the screen in light and dark mode before you call it done.

## Anti-slop
- web-style cards, gradients and hero sections inside a native window
- custom controls where a standard one exists
- an onboarding carousel that explains instead of doing
- badges, glows and shadows on everything

## Examples
### Like Wispr Flow
Said: make the app's UI minimal and clean like Wispr Flow, Swift style, clear, intuitive, conveys value
Prompt: Make the app's UI minimal and native, the way Wispr Flow feels: a tiny presence that shows up only while it's working and gets out of the way after. Use standard macOS conventions, one obvious primary action, and a first screen that shows the result the app produces. Keep the existing screens and behavior, and check screenshots in light and dark mode.

### Settings mess
Said: the settings window is a mess, nobody can find anything
Prompt: My settings window is hard to navigate. Regroup it the way macOS apps usually do, with plain descriptions and sensible defaults. Keep every setting that exists now.
