import Foundation

/// The app's identity, in one place. `scripts/build-mac.sh` writes the same
/// bundle id into Info.plist; a unit test checks the two match.
///
/// The bundle id is proposed in issue P2-02; the owner confirms it before
/// release (changing it later makes macOS ask for Accessibility again).
public enum AppIdentity {
    public static let bundleID = "dev.gethappy.happytelex"
    /// The name users see: menu bar, windows, Finder, Dock.
    public static let name = "happyTelex"

    /// Folder name under Application Support. Kept from the old name
    /// "Happy Telex" on purpose: renaming it would lose every saved
    /// learned word and excluded app.
    public static let supportFolderName = "Happy Telex"

    /// `~/Library/Application Support/Happy Telex`, where the two saved
    /// files live (D37): learned words and excluded app ids.
    public static func supportDirectory(fileManager: FileManager = .default) throws -> URL {
        let support = try fileManager.url(
            for: .applicationSupportDirectory, in: .userDomainMask,
            appropriateFor: nil, create: true
        )
        return support.appendingPathComponent(supportFolderName, isDirectory: true)
    }
}
