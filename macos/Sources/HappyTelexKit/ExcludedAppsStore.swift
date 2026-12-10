import Foundation

/// The user's changes to the built-in excluded apps (SPEC 6, rule 4; D37).
/// Only app bundle ids are kept, never anything typed.
///
/// The file stores what the user added and which built-in entries they
/// removed, not the whole list, so a later version can ship new defaults
/// without overwriting the user's choices.
public struct ExcludedAppsList: Equatable {
    /// Ids the user added that are not built in.
    public private(set) var added: Set<String>
    /// Built-in ids the user removed.
    public private(set) var removed: Set<String>
    public let defaults: Set<String>

    public init(added: Set<String> = [], removed: Set<String> = [], defaults: Set<String> = ExcludedApps.defaults) {
        self.defaults = defaults
        // Normalise: only valid ids, an added id is never a default, a
        // removed id is always a default.
        let a = added.filter(Self.isValidID)
        let r = removed.filter(Self.isValidID)
        self.added = a.subtracting(defaults)
        self.removed = r.intersection(defaults)
    }

    /// The list the shell uses: built-in, plus added, minus removed.
    public var effective: Set<String> {
        defaults.union(added).subtracting(removed)
    }

    public func contains(_ id: String) -> Bool {
        effective.contains(id)
    }

    /// Adds an app. Returns false (no change) if the id is not valid.
    @discardableResult
    public mutating func add(_ id: String) -> Bool {
        guard Self.isValidID(id) else { return false }
        if defaults.contains(id) {
            removed.remove(id)
        } else {
            added.insert(id)
        }
        return true
    }

    public mutating func remove(_ id: String) {
        if defaults.contains(id) {
            removed.insert(id)
        } else {
            added.remove(id)
        }
    }

    /// A bundle id: 1 to 255 characters of letters, digits, `.`, `-`, `_`.
    /// Anything else is rejected, so the file can never hold free text.
    public static func isValidID(_ id: String) -> Bool {
        guard !id.isEmpty, id.utf8.count <= 255 else { return false }
        return id.unicodeScalars.allSatisfy { s in
            (s >= "a" && s <= "z") || (s >= "A" && s <= "Z") || (s >= "0" && s <= "9")
                || s == "." || s == "-" || s == "_"
        }
    }
}

/// The excluded-apps file, next to `learned-words.json` (D37).
///
/// Location: `~/Library/Application Support/Happy Telex/excluded-apps.json`,
/// readable by the user only.
public struct ExcludedAppsStore {
    public let url: URL

    struct FileFormat: Codable {
        var version: Int
        var added: [String]
        var removed: [String]
    }

    public init(url: URL) {
        self.url = url
    }

    public static func defaultURL(fileManager: FileManager = .default) throws -> URL {
        try AppIdentity.supportDirectory(fileManager: fileManager)
            .appendingPathComponent("excluded-apps.json")
    }

    /// The saved changes, or the built-in list if there is no file. A
    /// damaged file is treated as no changes (and replaced at the next save).
    public func load(defaults: Set<String> = ExcludedApps.defaults) -> ExcludedAppsList {
        guard let data = try? Data(contentsOf: url), let list = Self.decode(data, defaults: defaults) else {
            return ExcludedAppsList(defaults: defaults)
        }
        return list
    }

    /// Writes atomically, readable by the user only.
    public func save(_ list: ExcludedAppsList) throws {
        let dir = url.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try Self.encode(list).write(to: url, options: [.atomic])
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
    }

    public static func encode(_ list: ExcludedAppsList) throws -> Data {
        let enc = JSONEncoder()
        enc.outputFormatting = [.prettyPrinted, .sortedKeys]
        return try enc.encode(FileFormat(version: 1, added: list.added.sorted(), removed: list.removed.sorted()))
    }

    public static func decode(_ data: Data, defaults: Set<String> = ExcludedApps.defaults) -> ExcludedAppsList? {
        guard let f = try? JSONDecoder().decode(FileFormat.self, from: data), f.version == 1 else {
            return nil
        }
        return ExcludedAppsList(added: Set(f.added), removed: Set(f.removed), defaults: defaults)
    }
}
