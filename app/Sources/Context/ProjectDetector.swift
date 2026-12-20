import Foundation

/// Finds the project the user is working in (IDE document/title, terminal shell cwd) and summarizes its stack.
enum ProjectDetector {
    static let terminals: Set<String> = [
        "com.apple.Terminal", "com.googlecode.iterm2", "com.mitchellh.ghostty", "dev.warp.Warp-Stable",
        "net.kovidgoyal.kitty", "org.alacritty", "com.github.wez.wezterm",
    ]
    private static let markers = [".git", "package.json", "Cargo.toml", "pyproject.toml", "go.mod", "Package.swift",
                                  "CLAUDE.md", "project.godot", "ProjectSettings"]
    private static let home = FileManager.default.homeDirectoryForCurrentUser.path
    /// macOS-protected folders: touching them triggers a file-access prompt. Never look inside, even when opted in.
    static let protectedDirs = ["Documents", "Desktop", "Downloads", "Library/Mobile Documents", "Library/CloudStorage"]
        .map { (FileManager.default.homeDirectoryForCurrentUser.path as NSString).appendingPathComponent($0) }
    static func isProtected(_ path: String) -> Bool {
        let p = (path as NSString).standardizingPath
        return protectedDirs.contains { p == $0 || p.hasPrefix($0 + "/") }
    }
    private static let lock = NSLock()
    nonisolated(unsafe) private static var hintCache: [String: [String]] = [:]
    nonisolated(unsafe) private static var nameCache: [String: String] = [:]

    static func root(bundleID: String?, pid: pid_t, windowTitle: String?, document: URL?) -> String? {
        if let doc = document, doc.isFileURL, let r = walkUp(doc.deletingLastPathComponent().path) { return r }
        let title = windowTitle ?? ""
        for path in pathsIn(title) { if let r = walkUp(path) { return r } }
        if let bundleID, terminals.contains(bundleID), let cwd = ShellCwd.best(terminalPID: pid, title: title) {
            return walkUp(cwd) ?? cwd
        }
        for name in folderNames(in: title) { if let r = lookup(folder: name) { return r } }
        return nil
    }

    /// Absolute or ~ paths in a window title ("user@mac: ~/code/app", "/Users/me/app — zsh").
    static func pathsIn(_ title: String) -> [String] {
        let regex = try! NSRegularExpression(pattern: #"(~|/Users)/[^\s:—–|]+"#)
        return regex.matches(in: title, range: NSRange(title.startIndex..., in: title)).compactMap {
            Range($0.range, in: title).map { String(title[$0]).replacingOccurrences(of: "~", with: home) }
        }.filter { !isProtected($0) && FileManager.default.fileExists(atPath: $0) }
    }

    /// "page.tsx — my-app — Cursor" -> ["my-app", ...]: plain segments that could be a folder name.
    static func folderNames(in title: String) -> [String] {
        title.components(separatedBy: CharacterSet(charactersIn: "—–|")).flatMap { $0.components(separatedBy: " - ") }
            .map { $0.trimmingCharacters(in: .whitespaces) }
            .filter { !$0.isEmpty && $0.count < 60 && !$0.contains(" ") && !$0.contains(".") }
    }

    /// Climbs from `path` to the nearest directory holding a project marker (stops at home).
    static func walkUp(_ path: String) -> String? {
        if isProtected(path) { return nil }
        var dir = URL(fileURLWithPath: path).standardizedFileURL
        var isDir: ObjCBool = false
        if FileManager.default.fileExists(atPath: dir.path, isDirectory: &isDir), !isDir.boolValue { dir.deleteLastPathComponent() }
        while dir.path.hasPrefix(home), dir.path != home {
            if markers.contains(where: { FileManager.default.fileExists(atPath: dir.appendingPathComponent($0).path) }) { return dir.path }
            dir.deleteLastPathComponent()
        }
        return nil
    }

    /// Resolves a bare folder name against the usual code directories (depth 2), cached.
    private static func lookup(folder: String) -> String? {
        if let hit = lock.withLock({ nameCache[folder] }) { return hit }
        let parents = ["", "Projects", "projects", "code", "Code", "dev", "Developer", "src", "repos", "GitHub"]
        let fm = FileManager.default
        for p in parents {
            let base = (home as NSString).appendingPathComponent(p)
            var candidates = [(base as NSString).appendingPathComponent(folder)]
            if let subs = try? fm.contentsOfDirectory(atPath: base) {
                candidates += subs.prefix(60).map { ((base as NSString).appendingPathComponent($0) as NSString).appendingPathComponent(folder) }
            }
            for c in candidates where markers.contains(where: { fm.fileExists(atPath: (c as NSString).appendingPathComponent($0)) }) {
                lock.withLock { nameCache[folder] = c }
                return c
            }
        }
        return nil
    }

    // MARK: stack hints

    private static let notable: Set<String> = [
        "react", "next", "vue", "nuxt", "svelte", "@sveltejs/kit", "astro", "solid-js", "angular", "remix", "vite",
        "tailwindcss", "framer-motion", "motion", "gsap", "three", "@react-three/fiber", "phaser", "pixi.js", "express",
        "fastify", "hono", "prisma", "drizzle-orm", "@supabase/supabase-js", "stripe", "electron", "react-native", "expo",
        "typescript", "zod", "trpc", "@trpc/server", "openai", "@anthropic-ai/sdk", "remotion", "shadcn",
    ]

    static func stackHints(root: String) -> [String] {
        if isProtected(root) { return [] }
        if let hit = lock.withLock({ hintCache[root] }) { return hit }
        var hints: [String] = []
        let fm = FileManager.default
        func has(_ f: String) -> Bool { fm.fileExists(atPath: (root as NSString).appendingPathComponent(f)) }
        func read(_ f: String) -> String? { try? String(contentsOfFile: (root as NSString).appendingPathComponent(f), encoding: .utf8) }

        if let data = read("package.json")?.data(using: .utf8),
           let pkg = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
            let deps = ((pkg["dependencies"] as? [String: Any]) ?? [:]).merging((pkg["devDependencies"] as? [String: Any]) ?? [:]) { a, _ in a }
            hints += deps.keys.filter(notable.contains).sorted()
            if hints.isEmpty { hints.append("node") }
        }
        if let cargo = read("Cargo.toml") { hints.append("rust"); hints += tomlDeps(cargo, section: "dependencies").prefix(6) }
        if let py = read("pyproject.toml") { hints.append("python"); hints += pyDeps(py).prefix(6) }
        else if has("requirements.txt") { hints.append("python") }
        if let gomod = read("go.mod") {
            hints.append("go")
            hints += gomod.split(separator: "\n").filter { $0.hasPrefix("\t") }.compactMap { $0.split(separator: " ").first?.split(separator: "/").last.map(String.init) }.prefix(5)
        }
        if has("Package.swift") { hints.append("swift") }
        if let v = read("ProjectSettings/ProjectVersion.txt") {
            hints.append("unity " + (v.split(separator: "\n").first?.split(separator: " ").last.map(String.init) ?? ""))
        }
        if has("project.godot") { hints.append("godot") }
        if has("CLAUDE.md") { hints.append("CLAUDE.md") }
        let result = Array(NSOrderedSet(array: hints.map { $0.trimmingCharacters(in: .whitespaces) })) as! [String]
        lock.withLock { hintCache[root] = result }
        return result
    }

    private static func tomlDeps(_ toml: String, section: String) -> [String] {
        var inSection = false, out: [String] = []
        for line in toml.split(separator: "\n").map({ $0.trimmingCharacters(in: .whitespaces) }) {
            if line.hasPrefix("[") { inSection = line == "[\(section)]"; continue }
            if inSection, let name = line.split(separator: "=").first?.trimmingCharacters(in: .whitespaces), !name.isEmpty, !name.hasPrefix("#") {
                out.append(name)
            }
        }
        return out
    }

    private static func pyDeps(_ toml: String) -> [String] {
        let regex = try! NSRegularExpression(pattern: #"^\s*"([A-Za-z0-9_.\-]+)"#, options: .anchorsMatchLines)
        return regex.matches(in: toml, range: NSRange(toml.startIndex..., in: toml)).compactMap {
            Range($0.range(at: 1), in: toml).map { String(toml[$0]).lowercased() }
        }
    }
}
