import AppKit

/// Main window routing: every menu bar item lands on its tab, the last tab is remembered, Cmd+N keys are 1...5.
@MainActor
func hubChecks() {
    section("main window routing")
    let want: [String: AppWindow] = [
        "Open slopTranslate": .main(nil), "History…": .main(.history), "Slop Report…": .main(.slopReport),
        "Settings…": .main(.settings), "Setup & Permissions…": .main(.setup),
    ]
    for (title, target) in want {
        check(StatusBarController.target(title) == target, "menu \"\(title)\" opens the main window at its tab",
              "\(String(describing: StatusBarController.target(title)))")
    }
    check(!StatusBarController.windowItems.contains { $0.target == .onboarding }, "  no menu item opens onboarding any more")
    check(StatusBarController.target("Quit slopTranslate") == nil, "  non-window items have no target")
    check(StatusBarController.windowItems.first { $0.title == "Settings…" }?.key == ",", "  Settings… keeps Cmd+,")
    check(HubTab.allCases.map(\.key) == ["1", "2", "3", "4", "5"], "tabs are Cmd+1 ... Cmd+5 in sidebar order")

    let suite = "slopUnitTests.hub"
    let d = UserDefaults(suiteName: suite)!
    d.removePersistentDomain(forName: suite)
    let fresh = HubRouter(defaults: d)
    check(fresh.tab == .home && fresh.settingsPage == .shortcut, "first open: Home, Settings on its first page")
    fresh.open(.slopReport)
    fresh.open(nil)
    check(fresh.tab == .slopReport, "\"Open slopTranslate\" (nil) keeps the last tab")
    fresh.open(.model)
    check(fresh.tab == .settings && fresh.settingsPage == .model, "a Settings page link jumps to Settings at that page")
    let relaunched = HubRouter(defaults: d)
    check(relaunched.tab == .settings && relaunched.settingsPage == .model, "last tab and page survive a relaunch")
    d.set(99, forKey: HubRouter.tabKey)
    d.set("nope", forKey: HubRouter.pageKey)
    let bad = HubRouter(defaults: d)
    check(bad.tab == .home && bad.settingsPage == .shortcut, "  a stale stored value falls back to Home")
    let nothing = HubRouter(defaults: nil)
    nothing.open(.history)
    check(HubRouter(defaults: nil).tab == .home, "  a router without defaults remembers nothing (previews)")
    d.removePersistentDomain(forName: suite)

    // Window manager: menu targets flow through to the router; the Slop Report fits the pane.
    let wm = WindowManager(router: HubRouter(defaults: nil))
    wm.router.open(AppWindow.setup.hubTab)
    check(wm.router.tab == .setup, "WindowManager routes .setup to the Setup tab")
    let s = HubView.reportScale(CGSize(width: HubView.size.width - HubView.sidebarWidth - 1, height: HubView.size.height))
    check(s * SlopReportCard.size.height + 40 + 20 + 32 <= HubView.size.height, "Slop Report card + buttons fit 560 pt", "\(s)")
    check(HubView.reportScale(CGSize(width: 2000, height: 2000)) <= 0.9, "  and never blow up past 0.9")
}
