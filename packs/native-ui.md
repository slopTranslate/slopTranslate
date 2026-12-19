---
id: native-ui
kind: domain
name: Native app UI (macOS, iOS, SwiftUI, AppKit, Electron, Tauri)
triggers: [swift!, swiftui!, appkit!, uikit!, xcode!, macos!, ios!, electron!, tauri!, nspanel!, sf symbols, menubar, window, windows, sidebar, toolbar, popover, onboarding, settings, minimal, clean, intuitive, native, "menu bar", "menu bar app", "mac app", "desktop app", "native app", "ios app", "iphone app", "the app", "app's ui", "apps ui", "app ui", "settings window", "swift style", "like wispr flow", "like wispr", "like raycast", "like things", "feels like a web app"]
apps: [com.apple.dt.xcode]
---
# Native app UI

## Vibe dictionary
- "like wispr flow" / "like wispr" -> tiny floating pill at the bottom center (non-activating NSPanel) that only appears while dictating, live waveform, menu bar extra as the home, a small hub window for history and settings, quiet monochrome chrome
- "like raycast" -> keyboard-first centered floating panel, instant search field, list rows with icons and shortcut hints
- "like apple" / "swift style" / "native" / "mac-like" -> system font (SF Pro) via text styles (.title, .headline, .body), SF Symbols, standard controls, semantic colors (.primary, .secondary), native window chrome
- "feels like a web app" / "not native" -> standard controls and menus, native titlebar and toolbar, keyboard shortcuts, no web-style cards or custom hover buttons
- "minimal" -> fewer elements per window, one primary action, secondary options moved into Settings (progressive disclosure)
- "clean" -> default system spacing, aligned leading edges, grouped Form sections, no decorative borders or shadows
- "clear" / "intuitive" -> one obvious primary action, plain sentence-case labels, standard placements (toolbar, sidebar, Settings window), shortcuts listed in menus
- "conveys value" / "show what it does" -> first-run moment that shows the core action working, explanatory empty states, visible results (history, counts)
- "black and white" / "monochrome" -> .primary and .secondary foreground only, tint set to primary, hierarchy through weight and opacity, no accent color
- "menu bar app" -> MenuBarExtra (window style), compact panel, Settings scene, no Dock icon (LSUIElement)
- "floating" / "overlay" / "pill" / "hud" -> non-activating NSPanel at floating level, joins all Spaces, never steals focus
- "glassy" / "frosted" / "translucent" -> system materials (.ultraThinMaterial, .regularMaterial), NSVisualEffectView vibrancy, Liquid Glass (.glassEffect on macOS 26)
- "settings look messy" -> Settings scene with TabView panes, Form with .formStyle(.grouped), toggles with plain labels and one-line footnotes
- "sidebar" -> NavigationSplitView with a source-list sidebar
- "toolbar" -> .toolbar with standard placements and SF Symbols
- "text too small" / "hierarchy is flat" -> text styles instead of fixed sizes, weight and .secondary color for hierarchy, Dynamic Type
- "icons look off" -> SF Symbols with consistent weight and scale, hierarchical rendering
- "smooth animations" / "smooth" -> SwiftUI springs (.smooth, .snappy), withAnimation, matchedGeometryEffect, contentTransition
- "bouncy" -> .bouncy spring or .spring(duration: 0.4, bounce: 0.3)
- "snappy" -> .snappy spring, short transitions, no delays
- "dark mode" -> semantic colors and materials that adapt, checked in both appearances
- "window size is weird" -> defaultSize, minimum sizes via .frame(minWidth:minHeight:), windowResizability
- "onboarding" -> short first-run window: one permission at a time with the reason before the system prompt, one practice run
- "permissions are confusing" -> explain why before the system dialog, deep link to the right System Settings pane, live status that updates when granted
- "loading" -> inline ProgressView, .redacted(reason: .placeholder) skeletons
- "empty screen" -> ContentUnavailableView with one action
- "keyboard" -> .keyboardShortcut, visible focus, full keyboard navigation
- "accessible" -> VoiceOver labels, Dynamic Type, Reduce Motion, sufficient contrast
- "electron looks webby" / "tauri looks webby" -> hidden-inset native titlebar, system font stack (-apple-system), vibrancy, native menus
- "ios app" -> NavigationStack, tab bar, sheets with detents, 44 pt touch targets

## Prompt skeleton
- Platform and framework from the stack (macOS SwiftUI/AppKit, iOS, Electron, Tauri) and the window or screen to change.
- Each vibe word as HIG terms; a named reference product with its concrete traits.
- System text styles, SF Symbols, semantic colors and materials; keep any palette the user named.
- Check: run the app and screenshot the changed window (both appearances if colors changed).

## Anti-slop
- No web vocabulary: no px, CSS, breakpoints, mobile/desktop widths or landing-page patterns.
- No accent color, new screens, features or copy the user didn't ask for.
- Don't invent view or file names; say "the settings window" and let the agent find it.

## Examples
### Settings feel webby
Said: the settings window looks like a website, make it feel native
Prompt: Make the settings window feel like a native macOS Settings window: a Settings scene with TabView panes, Form with .formStyle(.grouped), standard toggles and pickers with plain sentence-case labels, system text styles and SF Symbols. Remove web-style cards and custom buttons. Keep every existing setting and its behavior. Done when a screenshot in light and dark mode looks like a system settings pane.

### Menu bar popover
Said: the menu bar thing is too busy, make it simpler
Prompt: Simplify the menu bar panel: show only the primary action and the current status, and move secondary options into the Settings window. Use system text styles, .secondary for supporting text and SF Symbols. Don't remove any feature, only where it lives. Done when the panel shows at most one primary action at a glance.
