import Foundation

/// The app's identity, in one place. `macos/scripts/build.sh` writes the same
/// bundle id into Info.plist; a unit test checks the two match.
///
/// The bundle id is proposed in issue P2-02; the owner confirms it before
/// release (changing it later makes macOS ask for Accessibility again).
public enum AppIdentity {
    public static let bundleID = "dev.gethappy.happytelex"
    public static let name = "Happy Telex"

    /// `~/Library/Application Support/Happy Telex`, where the two saved
    /// files live (D37): learned words and excluded app ids.
    public static func supportDirectory(fileManager: FileManager = .default) throws -> URL {
        let support = try fileManager.url(
            for: .applicationSupportDirectory, in: .userDomainMask,
            appropriateFor: nil, create: true
        )
        return support.appendingPathComponent(name, isDirectory: true)
    }
}
