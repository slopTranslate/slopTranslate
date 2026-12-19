import Darwin
import Foundation

/// Working directory of the shell (or agent) running inside a terminal window, via libproc.
enum ShellCwd {
    static func best(terminalPID: pid_t, title: String) -> String? {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        let found = descendants(of: terminalPID).compactMap { pid in cwd(pid).map { (pid, $0) } }
            .filter { $0.1 != "/" && $0.1 != home }
        // Prefer the cwd the window title names (the visible tab), else the newest process.
        if let named = found.first(where: { title.contains(($0.1 as NSString).lastPathComponent) }) { return named.1 }
        return found.max { $0.0 < $1.0 }?.1
    }

    private static func descendants(of root: pid_t) -> [pid_t] {
        let count = proc_listallpids(nil, 0)
        guard count > 0 else { return [] }
        var pids = [pid_t](repeating: 0, count: Int(count) + 64)
        let n = Int(proc_listallpids(&pids, Int32(pids.count * MemoryLayout<pid_t>.size)))
        var children: [pid_t: [pid_t]] = [:]
        for pid in pids.prefix(max(n, 0)) where pid > 0 {
            var info = proc_bsdinfo()
            if proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, &info, Int32(MemoryLayout<proc_bsdinfo>.size)) > 0 {
                children[pid_t(info.pbi_ppid), default: []].append(pid)
            }
        }
        var out: [pid_t] = [], queue = children[root] ?? []
        while let pid = queue.popLast(), out.count < 200 {
            out.append(pid)
            queue += children[pid] ?? []
        }
        return out
    }

    private static func cwd(_ pid: pid_t) -> String? {
        var info = proc_vnodepathinfo()
        let size = Int32(MemoryLayout<proc_vnodepathinfo>.size)
        guard proc_pidinfo(pid, PROC_PIDVNODEPATHINFO, 0, &info, size) == size else { return nil }
        let path = withUnsafeBytes(of: &info.pvi_cdir.vip_path) { String(cString: $0.bindMemory(to: CChar.self).baseAddress!) }
        return path.isEmpty ? nil : path
    }
}
