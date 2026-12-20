import Foundation

/// API keys, one file per provider: ~/.config/sloptranslate/keys/<provider> (0600, dirs 0700).
/// Cerebras also reads the original ~/.config/sloptranslate/key (shared with the `slop` CLI) and saves there,
/// so existing setups keep working. `SLOP_API_KEY` overrides the Cerebras key.
///
/// Why not the Keychain (yet): without an Apple Team ID every re-signed build is a new identity on the item's ACL,
/// so macOS asks for the login password again and again. The Keychain path below is compiled only with
/// `-D KEYCHAIN` (for Developer ID builds) and is never called otherwise. Never log a key.
enum KeyStore {
    /// Overridable for the offline tests (they point it at a temp dir).
    nonisolated(unsafe) static var root = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(".config/sloptranslate")
    nonisolated(unsafe) static var environment = ProcessInfo.processInfo.environment
    static var file: URL { root.appendingPathComponent("key") }
    static func file(for p: ProviderID) -> URL { p == .cerebras ? file : root.appendingPathComponent("keys/\(p.rawValue)") }

    private static let lock = NSLock()
    nonisolated(unsafe) private static var cache: [ProviderID: String] = [:]

    /// The key for the provider picked in Settings (what onboarding and the menu bar status mean by "the key").
    static func load() -> String? { load(Settings.shared.provider) }
    @discardableResult static func save(_ key: String) -> Bool { save(key, for: Settings.shared.provider) }

    static func load(_ p: ProviderID) -> String? {
        if let hit = lock.withLock({ cache[p] }) { return hit }
        var key: String?
        if p == .cerebras, let env = environment["SLOP_API_KEY"], !env.isEmpty { key = env }
        let candidates = p == .cerebras ? [root.appendingPathComponent("keys/cerebras"), file] : [file(for: p)]
        for url in candidates where key == nil {
            if let raw = try? String(contentsOf: url, encoding: .utf8) {
                let k = raw.trimmingCharacters(in: .whitespacesAndNewlines)
                if !k.isEmpty { key = k }
            }
        }
        if let key { lock.withLock { cache[p] = key } }  // misses are re-read: a key file added by hand is picked up
        return key
    }

    static func hasKey(_ p: ProviderID) -> Bool { load(p) != nil }

    /// Empty string deletes the key.
    @discardableResult
    static func save(_ key: String, for p: ProviderID) -> Bool {
        let fm = FileManager.default
        let url = file(for: p)
        do {
            try fm.createDirectory(at: root, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            try fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true,
                                   attributes: [.posixPermissions: 0o700])
            if key.isEmpty {
                try? fm.removeItem(at: url)
                if p == .cerebras { try? fm.removeItem(at: root.appendingPathComponent("keys/cerebras")) }
            } else {
                // Create 0600 before writing, so the key is never readable by others even for a moment.
                if !fm.fileExists(atPath: url.path) { fm.createFile(atPath: url.path, contents: nil, attributes: [.posixPermissions: 0o600]) }
                try Data((key + "\n").utf8).write(to: url, options: .atomic)
                try fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
            }
            lock.withLock { cache[p] = key.isEmpty ? nil : key }
            return true
        } catch { return false }
    }

    /// Forget cached reads (tests, or after the user edits key files by hand).
    static func reload() { lock.withLock { cache = [:] } }
}

#if KEYCHAIN
import Security

/// For signed Developer ID builds only: stable Team ID -> stable ACL -> no repeated prompts.
enum KeychainStore {
    private static let base: [String: Any] = [kSecClass as String: kSecClassGenericPassword,
                                              kSecAttrService as String: "dev.sloptranslate.app",
                                              kSecAttrAccount as String: "api-key"]
    static func read() -> String? {
        var q = base
        q[kSecReturnData as String] = true
        q[kSecMatchLimit as String] = kSecMatchLimitOne
        var out: AnyObject?
        guard SecItemCopyMatching(q as CFDictionary, &out) == errSecSuccess, let data = out as? Data else { return nil }
        return String(data: data, encoding: .utf8)
    }
    static func write(_ key: String) -> Bool {
        SecItemDelete(base as CFDictionary)
        var add = base
        add[kSecValueData as String] = Data(key.utf8)
        return SecItemAdd(add as CFDictionary, nil) == errSecSuccess
    }
}
#endif
