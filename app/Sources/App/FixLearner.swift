import AppKit
import ApplicationServices

/// "Learn from my fixes": after a paste, keep a reference to the focused field and look at it again only at a few
/// moments (the next hotkey press, an app switch, 20 s and 60 s after the paste). The engine says which words the
/// user swapped ("taxes" -> "texts"); only those pairs are kept. The field's text is never logged, stored or sent.
/// Bounded by design: two one-shot timers per paste and one app-switch observer; the reference is dropped after the
/// 60 s look or the next paste. Engines that can't learn (the Swift fallback) never read the field.
@MainActor
final class FixLearner {
    /// One-shot looks after a paste, in seconds; the last one ends the watch.
    static let looks: [TimeInterval] = [20, 60]
    /// Fields longer than this (UTF-16 units) are skipped: a whole document, not a prompt box.
    static let maxValueLength = 100_000

    private struct Watch { let element: AXUIElement; let pasted: String; var learned: Set<DictionaryTerm> = [] }
    private var watch: Watch?
    private var timers: [DispatchWorkItem] = []
    nonisolated(unsafe) private var observer: NSObjectProtocol?
    private let engine: PromptEngine
    private let enabled: () -> Bool
    private let store: () -> DictionaryStore
    /// Pairs learned for the first time from this paste.
    var onLearned: (([DictionaryTerm]) -> Void)?

    init(engine: PromptEngine, enabled: @escaping () -> Bool = { Settings.shared.learnFixes },
         store: @escaping () -> DictionaryStore = { DictionaryStore.shared }) {
        self.engine = engine
        self.enabled = enabled
        self.store = store
        observer = NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.look() }
        }
    }

    deinit { observer.map(NSWorkspace.shared.notificationCenter.removeObserver) }

    var isWatching: Bool { watch != nil }

    /// A paste just landed: watch the focused field (never a password field).
    func pasted(_ text: String) {
        drop()
        guard enabled(), engine.canLearn, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
              let el = FocusInspector.focusedElement(), !Self.isSecure(el) else { return }
        AXUIElementSetMessagingTimeout(el, 0.15)
        watch = Watch(element: el, pasted: text)
        for (i, delay) in Self.looks.enumerated() {
            let last = i == Self.looks.count - 1
            let w = DispatchWorkItem { [weak self] in MainActor.assumeIsolated { self?.look(final: last) } }
            timers.append(w)
            DispatchQueue.main.asyncAfter(deadline: .now() + delay, execute: w)
        }
    }

    /// The next hotkey press: the user is done with that field for now.
    func hotkeyPressed() { look() }

    /// Read the field once, learn what changed. `final` ends the watch either way.
    func look(final: Bool = false) {
        defer { if final { drop() } }
        guard let w = watch else { return }
        guard enabled() else { drop(); return }
        guard !Self.isSecure(w.element), let now = AX.string(w.element, kAXValueAttribute),
              now.utf16.count <= Self.maxValueLength else { return }
        let fresh = Self.newFixes(engine.learn(pasted: w.pasted, now: now), known: w.learned)
        guard !fresh.isEmpty else { return }
        watch?.learned.formUnion(fresh)
        let s = store()
        for f in fresh { s.add(heard: f.heard, meant: f.meant, source: .learned) }
        Log.info("learned \(fresh.count) fix(es) from a paste")  // never the words or the field
        onLearned?(fresh)
    }

    func drop() {
        timers.forEach { $0.cancel() }
        timers = []
        watch = nil
    }

    /// Fixes worth keeping: a real "should be", not seen already for this paste, no duplicates.
    nonisolated static func newFixes(_ fixes: [DictionaryTerm], known: Set<DictionaryTerm>) -> [DictionaryTerm] {
        var seen = known
        return fixes.filter { !$0.meant.trimmingCharacters(in: .whitespaces).isEmpty && seen.insert($0).inserted }
    }

    private static func isSecure(_ el: AXUIElement) -> Bool {
        let secure = kAXSecureTextFieldSubrole as String
        return AX.string(el, kAXRoleAttribute) == secure || AX.string(el, kAXSubroleAttribute) == secure
    }
}
