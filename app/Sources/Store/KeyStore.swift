import Foundation

/// API key storage. Runtime source of truth: ~/.config/sloptranslate/key (0600, dir 0700), shared with the `slop` CLI.
///
/// Why not the Keychain (yet): without an Apple Team ID every re-signed build is a new identity on the item's ACL,
/// so macOS asks for the login password again and again. The Keychain path below is compiled only with
/// `-D KEYCHAIN` (for Developer ID builds) and is never called otherwise. Never log the key.
enum KeyStore {
    static let file = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(".config/sloptranslate/key")
    nonisolated(unsafe) private static var cached: String?

    static func load() -> String? {
        if let cached { return cached }
        if let env = ProcessInfo.processInfo.environment["SLOP_API_KEY"], !env.isEmpty { cached = env; return env }
        guard let raw = try? String(contentsOf: file, encoding: .utf8) else { return nil }
        let key = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        cached = key.isEmpty ? nil : key
        return cached
    }

    @discardableResult
    static func save(_ key: String) -> Bool {
        let fm = FileManager.default
        let dir = file.deletingLastPathComponent()
        do {
            try fm.createDirectory(at: dir, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            if key.isEmpty {
                try? fm.removeItem(at: file)
            } else {
                try Data((key + "\n").utf8).write(to: file, options: .atomic)
                try fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: file.path)
            }
            cached = key.isEmpty ? nil : key
            return true
        } catch { return false }
    }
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
