import Foundation

/// Cheap local cleanup for raw dictation and the AI-failure fallback: drop fillers, fix casing and the final stop.
enum TextCleanup {
    private static let fillers = try! NSRegularExpression(
        pattern: #"\b(?:(?:u+h+|u+m+|e+r+m*|h+m+|you know|i mean)\b|like,)\s*,?\s*"#, options: [.caseInsensitive])

    static func clean(_ text: String) -> String {
        var s = text.trimmingCharacters(in: .whitespacesAndNewlines)
        s = fillers.stringByReplacingMatches(in: s, range: NSRange(s.startIndex..., in: s), withTemplate: "")
        s = s.replacingOccurrences(of: #"\s{2,}"#, with: " ", options: .regularExpression)
            .replacingOccurrences(of: #"^(so|okay|ok|well)\s*,?\s+"#, with: "", options: [.regularExpression, .caseInsensitive])
            .trimmingCharacters(in: CharacterSet.whitespaces.union(.init(charactersIn: ",")))
        guard let first = s.first else { return "" }
        s = first.uppercased() + s.dropFirst()
        if let last = s.last, !".!?".contains(last) { s += "." }
        return s
    }
}
