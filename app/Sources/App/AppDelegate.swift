import AppKit

/// Wires the pieces together. Each piece is small and owns one job; this file only connects them.
@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let pill = PillModel()
    private lazy var panel = PillPanel(model: pill)
    private lazy var controller = DictationController(pill: pill)
    private let hotkey = HotkeyMonitor()
    private let statusBar = StatusBarController()
    private let windows = WindowManager()
    private var tapRetry: Timer?

    func applicationDidFinishLaunching(_ note: Notification) {
        pill.onVisibilityChange = { [weak self] visible in
            guard let self else { return }
            visible ? self.panel.present() : self.panel.dismiss()
            self.statusBar.setRecording(visible && self.pill.phase == .recording)
        }
        statusBar.openWindow = { [weak self] in self?.windows.show($0) }
        statusBar.statusLine = { [weak self] in self?.statusLine }
        controller.onNeedsSetup = { [weak self] in self?.windows.show(.onboarding) }
        windows.onHandoff = { [weak self] in
            guard let self else { return }
            PillModel.hintPending = true
            self.windows.shrinkAway(.onboarding, toward: self.statusBar.iconFrame) { self.pill.showHint() }
        }
        windows.installMainMenu()
        controller.prepareAudio()

        hotkey.choice = Settings.shared.hotkey
        hotkey.isBusy = { [weak self] in MainActor.assumeIsolated { self?.controller.phase != .idle } }
        hotkey.canUndo = { [weak self] in MainActor.assumeIsolated { self?.controller.canUndo ?? false } }
        hotkey.onOtherKey = { [weak self] in MainActor.assumeIsolated { self?.controller.userTyped() } }
        hotkey.onEvent = { [weak self] event in
            MainActor.assumeIsolated {
                guard let self else { return }
                switch event {
                case .down: self.controller.keyDown()
                case .up(let raw): self.controller.keyUp(raw: raw)
                case .cancel: self.controller.cancel()
                case .tap: self.controller.cancel(silent: true)
                case .undo: self.controller.undoLastPaste()
                }
            }
        }
        startHotkey()
        observeSettings()

        NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main) { note in
            guard let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication else { return }
            MainActor.assumeIsolated { AccessibilityOptIn.apply(to: app) }
        }
        if let front = NSWorkspace.shared.frontmostApplication { AccessibilityOptIn.apply(to: front) }

        Task { await SpeechService.shared.prepare() }
        if !Settings.shared.onboarded || !Permission.allRequiredGranted { windows.show(.onboarding) }
        else if PillModel.hintPending { pill.showHint() }  // until the first real dictation
        let perms = Permission.allCases.map { "\($0.title)=\($0.granted)" }.joined(separator: " ")
        Log.info("launched, engine=\(controller.engineName), hotkey active=\(hotkey.isActive), \(perms)")
    }

    /// The tap only works once Accessibility is granted; retry every 2 s until it does (stops itself).
    private func startHotkey() {
        if hotkey.start() { return }
        tapRetry = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] timer in
            MainActor.assumeIsolated {
                guard let self else { timer.invalidate(); return }
                if self.hotkey.start() {  // Accessibility just granted
                    timer.invalidate()
                    self.controller.prepareAudio()
                    Log.info("hotkey tap active")
                }
            }
        }
    }

    private func observeSettings() {
        NotificationCenter.default.addObserver(forName: UserDefaults.didChangeNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.hotkey.choice = Settings.shared.hotkey }
        }
    }

    private var statusLine: String? {
        if !Permission.allRequiredGranted { return "Permissions needed: open Setup" }
        if !hotkey.isActive { return "Hotkey inactive: check Accessibility" }
        if case .downloading(let p) = SpeechService.shared.status { return "Downloading speech model \(Int(p * 100))%" }
        if ModelRouter.chain(settings: Settings.shared).isEmpty { return "No API key: pasting raw text" }
        return nil
    }

    @objc func openSettingsWindow() { windows.show(.settings) }

    /// Dock icon clicked (it only shows while the main window is open), or the app opened again from Finder.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !windows.isHubOpen { windows.show(.main(nil)) }
        return true
    }
}
