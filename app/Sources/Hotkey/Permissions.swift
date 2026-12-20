import AppKit
import AVFoundation
import ApplicationServices
import Speech

/// The only two permissions the app asks for (same footprint as Wispr Flow). No Input Monitoring, no Screen Recording.
/// Speech Recognition is not one of them: SpeechAnalyzer runs without it; only the SFSpeechRecognizer fallback asks.
enum Permission: CaseIterable, Identifiable {
    case microphone, accessibility
    var id: Self { self }

    var title: String { self == .microphone ? "Microphone" : "Accessibility" }
    var why: String {
        self == .microphone ? "Hears you only while you hold the key."
                            : "Catches the key, reads the app you're in, pastes the prompt."
    }

    var granted: Bool {
        switch self {
        case .microphone: AVCaptureDevice.authorizationStatus(for: .audio) == .authorized
        case .accessibility: AXIsProcessTrusted()
        }
    }

    func request() {
        switch self {
        case .microphone:
            if AVCaptureDevice.authorizationStatus(for: .audio) == .notDetermined {
                AVCaptureDevice.requestAccess(for: .audio) { _ in }
            } else { openSettings() }
        case .accessibility:
            // No AXIsProcessTrustedWithOptions(prompt: true): its system alert stays on screen after the switch is
            // turned on. Open the pane directly; onboarding shows the one-line instruction, a draggable app tile
            // (for when the app isn't listed yet) and polls trust every 0.5 s.
            openSettings()
        }
    }

    func openSettings() {
        let anchor = self == .microphone ? "Privacy_Microphone" : "Privacy_Accessibility"
        NSWorkspace.shared.open(URL(string: "x-apple.systempreferences:com.apple.preference.security?\(anchor)")!)
    }

    static var allRequiredGranted: Bool { allCases.allSatisfy(\.granted) }

    /// Asked lazily, only if the SFSpeechRecognizer fallback is actually used.
    static func ensureLegacySpeechAuthorization() {
        if SFSpeechRecognizer.authorizationStatus() == .notDetermined { SFSpeechRecognizer.requestAuthorization { _ in } }
    }
}

/// The "Press Globe key to" system setting. We swallow Fn while dictating; "Do Nothing" is the belt to that brace.
enum GlobeKeySetting {
    static var isDoNothing: Bool {
        UserDefaults(suiteName: "com.apple.HIToolbox")?.object(forKey: "AppleFnUsageType") as? Int == 0
    }
    static func setDoNothing() {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/defaults")
        p.arguments = ["write", "com.apple.HIToolbox", "AppleFnUsageType", "-int", "0"]
        try? p.run()
        p.waitUntilExit()
    }
}
