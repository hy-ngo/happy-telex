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

    /// The user guide in Vietnamese (docs/HUONG-DAN.md), opened from the
    /// menu in the default browser (D47). Opening it sends nothing but the
    /// page request.
    public static let guideURL = URL(string: "https://github.com/hy-ngo/happy-telex/blob/main/docs/HUONG-DAN.md")!

    /// The version line at the bottom of the menu (D47), from the app's
    /// Info.plist: "happyTelex 0.1.0 (bản 28)". The build number is the
    /// commit count `scripts/build-mac.sh` writes. Without an Info.plist
    /// (`swift run`), just the name.
    public static func versionLine(info: [String: Any]?) -> String {
        let version = info?["CFBundleShortVersionString"] as? String
        let build = info?["CFBundleVersion"] as? String
        switch (version, build) {
        case let (v?, b?): return "\(name) \(v) (bản \(b))"
        case let (v?, nil): return "\(name) \(v)"
        default: return name
        }
    }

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
