import Foundation

enum Handoff {
    static var file: URL? {
        guard let group = Bundle.main.object(forInfoDictionaryKey: "MurmurGroup") as? String else { return nil }
        return FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group)?
            .appendingPathComponent("pending.txt")
    }
    static func prepare(_ text: String) throws {
        guard let url = file else { throw CocoaError(.fileNoSuchFile) }
        try Data(text.utf8).write(to: url, options: [.atomic, .completeFileProtection])
    }
    static func clear() {
        if let url = file { try? FileManager.default.removeItem(at: url) }
    }
    static func take() -> String? {
        guard let url = file, let data = try? Data(contentsOf: url),
              let date = try? url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate,
              abs(date.timeIntervalSinceNow) < 300,
              let text = String(data: data, encoding: .utf8) else { clear(); return nil }
        do { try FileManager.default.removeItem(at: url) } catch { return nil }
        return text
    }
}
