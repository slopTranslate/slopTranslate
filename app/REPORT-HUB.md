# Main window (hub): report

## What changed
- **One window, five tabs.** `Sources/UI/Hub.swift` adds the main window: a fixed 196 pt sidebar (brand, five tabs with the sliding ink plate from the mode switch, a Cmd+N hint per tab, and a footer that shows "Hold fn to talk" or, if something is broken, "Permissions needed" / "No API key" linking to the fix). It opens at 780x560, can be resized (minimum 720x500), and remembers its size and position (frame autosave).
  - **Home:** "Hold [fn] anywhere and talk." as the heading, then all-time prompts, terms learned, slop removed this week, the mode switch, and the last 3 prompts with Copy and a "See all" link. A banner with a one-click fix appears when permissions or the key are missing.
  - **History:** the existing `HistoryList`. Its "Slop Report" link now switches tabs.
  - **Slop Report:** the existing `SlopReportView`, with the card scaled to fit the pane (new `fit:` parameter; it grows with the window, up to 0.9).
  - **Settings:** the existing `SettingsView`, split into pages (new `page:` parameter) under a text tab strip: Shortcut (hold-to-talk + mode), Model (editor opens expanded), Privacy (read project files, plus where history and keys live), Personality (Streamer mode, or a locked teaser), General (launch at login, version). The standalone all-in-one layout still renders when `page` is nil.
  - **Setup & Permissions:** Microphone and Accessibility with Allow / Open Settings (re-polled every second), Model and Shortcut rows that jump into their Settings page, and "Run setup again", which opens onboarding.
- **Everything opens the one window.** `AppWindow` is now `.main(HubTab?)` or `.onboarding`. The menu bar gets "Open slopTranslate" (Cmd+O, opens the last tab) at the top. History…, Slop Report…, Settings… and Setup & Permissions… open their tabs. Copy Last Result, the modes, Streamer Mode and Quit stay. First-run onboarding is still its own black window.
- **Reachable without the menu bar.** Opening the window switches the app to `.regular` (Dock icon, Cmd-Tab), and closing it switches back to `.accessory`. Clicking the Dock icon, or opening the app again from Finder, reopens the window at its last tab. The app had no .icns, so the Dock icon is drawn at runtime: a white settle-wave on a black squircle (`AppIcon`).
- **Main menu** (new; there was none): an app menu with About, Settings… Cmd+, Hide and Quit; Edit, so Cut/Copy/Paste/Undo now work in the key fields; View with tabs on Cmd+1 to Cmd+5; Window with Minimize and Close Cmd+W. The sidebar buttons also carry Cmd+1 to Cmd+5, and Cmd+, works in the window.
- **Remembered:** the last tab and the last Settings page (`hub.lastTab`, `hub.settingsPage` in UserDefaults).

## PNGs (`app/build-ui/design-preview/`)
| Tab | Dark | Light | Extra states |
|---|---|---|---|
| Home | hub-1-home-dark | hub-1-home-light | hub-1b-home-empty-no-key-light, hub-1c-home-needs-permissions-dark |
| History | hub-2-history-dark | hub-2-history-light | |
| Slop Report | hub-3-slop-report-dark | hub-3-slop-report-light | hub-6b-large-slop-report-dark (1100x820) |
| Settings | hub-4-settings-shortcut-dark | hub-4-settings-shortcut-light | hub-4b-model, 4c-privacy, 4d-personality, 4e-general (dark), hub-4f-settings-personality-locked-light, hub-6-min-size-settings-model-light (720x500) |
| Setup | hub-5-setup-dark (Accessibility missing) | hub-5-setup-light | hub-5b-setup-all-done-light |
| Dock icon | hub-dock-icon | | |

Every hub PNG was checked at full size. The previews use sample data and a router with no persistence, so they never write the real app's defaults.

## Verified
- `make BUILD=build-ui` builds and signs. `make BUILD=build-ui unit` gives 79 passed, 0 failed, including new `Tests/HubTests.swift`: each menu item maps to its tab, no menu item opens onboarding, Cmd+N order, nil keeps the last tab, a page link jumps to Settings, tab and page survive a relaunch, a stale stored value falls back to Home, a router with no defaults stores nothing, and the Slop Report scale fits 560 pt.
- `--design-preview` renders 99 PNGs with no FAILED lines.

## Not verified (offscreen renders can't show it; the app was not launched)
- Dock icon appearing and disappearing, Cmd-Tab, and reopening from the Dock.
- Traffic-light placement over the sidebar. The previews use a borderless window, and the sidebar leaves 52 pt at the top for the buttons.
- Live permission re-polling, the Allow and Open Settings buttons, and Cmd+1 to 5, Cmd+, and Cmd+W in the real key window.
- Frame autosave across relaunches, and the matched-geometry plate animation.

## Next step
Relaunch the real app from this build. Open the window from the menu bar, check the Dock icon and Cmd-Tab, press Cmd+1 to 5 and Cmd+W, then click the Dock icon to reopen it.
