import Foundation
import XCTest
@testable import HappyTelexKit

private func tempURL(_ name: String) -> URL {
    FileManager.default.temporaryDirectory
        .appendingPathComponent(UUID().uuidString)
        .appendingPathComponent(name)
}

/// Excluded apps: built-in list plus the user's changes (D37).
final class ExcludedAppsTests: XCTestCase {
    let defaults: Set<String> = ["com.apple.Terminal", "com.1password.1password"]

    func testStartsWithTheBuiltInList() {
        let list = ExcludedAppsList(defaults: defaults)
        XCTAssertEqual(list.effective, defaults)
        XCTAssertEqual(ExcludedAppsList().effective, ExcludedApps.defaults)
    }

    func testAddAndRemoveANewApp() {
        var list = ExcludedAppsList(defaults: defaults)
        XCTAssertTrue(list.add("com.tinyspeck.slackmacgap"))
        XCTAssertTrue(list.contains("com.tinyspeck.slackmacgap"))
        XCTAssertEqual(list.added, ["com.tinyspeck.slackmacgap"])
        list.remove("com.tinyspeck.slackmacgap")
        XCTAssertFalse(list.contains("com.tinyspeck.slackmacgap"))
        XCTAssertEqual(list, ExcludedAppsList(defaults: defaults))
    }

    func testRemoveABuiltInAppAndAddItBack() {
        var list = ExcludedAppsList(defaults: defaults)
        list.remove("com.apple.Terminal")
        XCTAssertFalse(list.contains("com.apple.Terminal"))
        XCTAssertEqual(list.removed, ["com.apple.Terminal"])
        XCTAssertTrue(list.contains("com.1password.1password"))
        list.add("com.apple.Terminal")
        XCTAssertTrue(list.contains("com.apple.Terminal"))
        XCTAssertEqual(list.removed, [])
        XCTAssertEqual(list.added, [], "a built-in id is never stored as added")
    }

    func testOnlyBundleIDsAreAccepted() {
        var list = ExcludedAppsList(defaults: defaults)
        for bad in ["", "hello world", "xin chào", "a/b", "com.x\n", String(repeating: "a", count: 256)] {
            XCTAssertFalse(list.add(bad), bad)
        }
        XCTAssertEqual(list.effective, defaults)
        XCTAssertTrue(ExcludedAppsList.isValidID("dev.warp.Warp-Stable"))
        XCTAssertTrue(ExcludedAppsList.isValidID("com.example.my_app"))
    }

    func testRoundTripsThroughTheFile() throws {
        let store = ExcludedAppsStore(url: tempURL("excluded-apps.json"))
        defer { try? FileManager.default.removeItem(at: store.url.deletingLastPathComponent()) }
        XCTAssertEqual(store.load(defaults: defaults), ExcludedAppsList(defaults: defaults), "no file")

        var list = ExcludedAppsList(defaults: defaults)
        list.add("com.tinyspeck.slackmacgap")
        list.remove("com.apple.Terminal")
        try store.save(list)
        XCTAssertEqual(store.load(defaults: defaults), list)

        let attrs = try FileManager.default.attributesOfItem(atPath: store.url.path)
        XCTAssertEqual((attrs[.posixPermissions] as? NSNumber)?.intValue, 0o600)

        // The file holds the ids only.
        let json = try JSONSerialization.jsonObject(with: Data(contentsOf: store.url)) as? [String: Any]
        XCTAssertEqual(Set(json?.keys ?? [:].keys), ["version", "added", "removed"])
        XCTAssertEqual(json?["added"] as? [String], ["com.tinyspeck.slackmacgap"])
        XCTAssertEqual(json?["removed"] as? [String], ["com.apple.Terminal"])
    }

    func testANewBuiltInAppReachesUsersWhoChangedTheList() throws {
        var old = ExcludedAppsList(defaults: defaults)
        old.add("com.tinyspeck.slackmacgap")
        old.remove("com.apple.Terminal")
        let data = try ExcludedAppsStore.encode(old)
        let newer = defaults.union(["com.mitchellh.ghostty"])
        let loaded = try XCTUnwrap(ExcludedAppsStore.decode(data, defaults: newer))
        XCTAssertEqual(loaded.effective, ["com.1password.1password", "com.mitchellh.ghostty", "com.tinyspeck.slackmacgap"])
    }

    func testDamagedOrEditedFileIsCleanedUp() throws {
        XCTAssertNil(ExcludedAppsStore.decode(Data("not json".utf8)))
        XCTAssertNil(ExcludedAppsStore.decode(Data(#"{"version":2,"added":[],"removed":[]}"#.utf8)))
        let messy = Data(#"{"version":1,"added":["com.apple.Terminal","bad id","com.x.y"],"removed":["com.not.builtin"]}"#.utf8)
        let list = try XCTUnwrap(ExcludedAppsStore.decode(messy, defaults: defaults))
        XCTAssertEqual(list.added, ["com.x.y"])
        XCTAssertEqual(list.removed, [])
        XCTAssertEqual(list.effective, defaults.union(["com.x.y"]))

        let store = ExcludedAppsStore(url: tempURL("excluded-apps.json"))
        defer { try? FileManager.default.removeItem(at: store.url.deletingLastPathComponent()) }
        try FileManager.default.createDirectory(at: store.url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("garbage".utf8).write(to: store.url)
        XCTAssertEqual(store.load(defaults: defaults), ExcludedAppsList(defaults: defaults))
    }

    func testBothFilesLiveInTheSameFolder() throws {
        XCTAssertEqual(
            try ExcludedAppsStore.defaultURL().deletingLastPathComponent(),
            try LearnedStore.defaultURL().deletingLastPathComponent()
        )
        XCTAssertEqual(try ExcludedAppsStore.defaultURL().lastPathComponent, "excluded-apps.json")
    }
}

/// Learned words edited from the menu go through the engine (D32).
final class LearnedEditingTests: XCTestCase {
    let last = LearnedWord(word: "last", reading: .vietnamese)
    let test = LearnedWord(word: "test", reading: .vietnamese)

    func testRemoveOneWord() {
        let e = CoreEngine()!
        XCTAssertEqual(e.loadLearned([last, test]), 2)
        let saved = LearnedEditing.remove("last", in: e)
        XCTAssertEqual(saved, [test])
        XCTAssertEqual(e.learnedList(), [test])
        XCTAssertNil(e.takeLearnedChange(), "a menu edit is saved by the menu, not reported as learning")
    }

    func testRemovedWordGoesBackToItsDefault() {
        let e = CoreEngine()!
        e.loadLearned([last])
        XCTAssertEqual(feed("last ", e), "lát ")
        _ = LearnedEditing.remove("last", in: e)
        XCTAssertEqual(feed("last ", e), "last ")
    }

    func testRemovingAnUnknownWordChangesNothing() {
        let e = CoreEngine()!
        e.loadLearned([last, test])
        XCTAssertEqual(LearnedEditing.remove("nope", in: e).count, 2)
    }

    func testClearAll() throws {
        let e = CoreEngine()!
        e.loadLearned([last, test])
        let saved = LearnedEditing.clear(in: e)
        XCTAssertEqual(saved, [])
        XCTAssertEqual(e.learnedList(), [])

        let store = LearnedStore(url: tempURL("learned-words.json"))
        defer { try? FileManager.default.removeItem(at: store.url.deletingLastPathComponent()) }
        try store.save(saved)
        XCTAssertEqual(store.load(), [])
    }

    func testListMatchesWhatWasLoaded() {
        let e = CoreEngine()!
        XCTAssertEqual(e.learnedList(), [])
        e.loadLearned([last])
        XCTAssertEqual(e.learnedList(), [last])
    }

    func testPreferredFormForTheMenu() {
        let scratch = CoreEngine()!
        XCTAssertEqual(LearnedEditing.preferredForm(of: last, scratch: scratch), "lát")
        XCTAssertEqual(LearnedEditing.preferredForm(of: LearnedWord(word: "max", reading: .vietnamese), scratch: scratch), "mã")
        XCTAssertEqual(LearnedEditing.preferredForm(of: LearnedWord(word: "last", reading: .english), scratch: scratch), "last")
    }

    /// Types keys straight into the engine and returns what the app shows.
    private func feed(_ keys: String, _ e: CoreEngine) -> String {
        var screen: [Unicode.Scalar] = []
        for s in keys.unicodeScalars {
            let a = s == " " ? e.feedBoundary(s) : e.feedKey(s)
            if a.kind != .passThrough {
                screen.removeLast(min(a.backspaces, screen.count))
                screen.append(contentsOf: a.text.unicodeScalars)
            }
            if a.kind != .replace { screen.append(s) }
        }
        return String(String.UnicodeScalarView(screen))
    }
}

/// One bundle id everywhere.
final class AppIdentityTests: XCTestCase {
    func testBuildScriptUsesTheSameBundleID() throws {
        let script = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("scripts/build-mac.sh")
        let text = try String(contentsOf: script, encoding: .utf8)
        XCTAssertTrue(text.contains("<key>CFBundleIdentifier</key><string>\(AppIdentity.bundleID)</string>"))
        // A menu bar app: no Dock icon.
        XCTAssertTrue(text.contains("<key>LSUIElement</key><true/>"))
        // The version line reads these two keys (D47).
        XCTAssertTrue(text.contains("<key>CFBundleShortVersionString</key>"))
        XCTAssertTrue(text.contains("<key>CFBundleVersion</key>"))
    }

    func testVersionLine() {
        XCTAssertEqual(
            AppIdentity.versionLine(info: ["CFBundleShortVersionString": "0.1.0", "CFBundleVersion": "28"]),
            "happyTelex 0.1.0 (bản 28)")
        XCTAssertEqual(AppIdentity.versionLine(info: ["CFBundleShortVersionString": "0.1.0"]), "happyTelex 0.1.0")
        XCTAssertEqual(AppIdentity.versionLine(info: nil), "happyTelex")
    }

    func testGuideIsTheVietnameseGuideOnGitHub() {
        XCTAssertEqual(AppIdentity.guideURL.scheme, "https")
        XCTAssertEqual(AppIdentity.guideURL.host, "github.com")
        XCTAssertTrue(AppIdentity.guideURL.path.hasSuffix("/docs/HUONG-DAN.md"))
    }
}
