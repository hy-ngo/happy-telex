import Foundation

/// The learned-words file (SPEC, Learning; D32). This is the only file the
/// app writes about typing: each entry is a word and its preferred reading.
///
/// Location: `~/Library/Application Support/Happy Telex/learned-words.json`.
public struct LearnedStore {
    public let url: URL

    struct FileFormat: Codable {
        var version: Int
        var words: [LearnedWord]
    }

    public init(url: URL) {
        self.url = url
    }

    public static func defaultURL(fileManager: FileManager = .default) throws -> URL {
        let support = try fileManager.url(
            for: .applicationSupportDirectory, in: .userDomainMask,
            appropriateFor: nil, create: true
        )
        return support
            .appendingPathComponent("Happy Telex", isDirectory: true)
            .appendingPathComponent("learned-words.json")
    }

    /// The saved list, or an empty list if there is no file. A damaged file
    /// is treated as empty (and replaced at the next save).
    public func load() -> [LearnedWord] {
        guard let data = try? Data(contentsOf: url) else { return [] }
        return Self.decode(data) ?? []
    }

    /// Writes the list atomically, readable by the user only.
    public func save(_ words: [LearnedWord]) throws {
        let dir = url.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try Self.encode(words).write(to: url, options: [.atomic])
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
    }

    public static func encode(_ words: [LearnedWord]) throws -> Data {
        let enc = JSONEncoder()
        enc.outputFormatting = [.prettyPrinted, .sortedKeys]
        return try enc.encode(FileFormat(version: 1, words: words))
    }

    public static func decode(_ data: Data) -> [LearnedWord]? {
        guard let f = try? JSONDecoder().decode(FileFormat.self, from: data), f.version == 1 else {
            return nil
        }
        return f.words
    }
}
