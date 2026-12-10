import XCTest
@testable import HappyTelexKit

/// Issue #36: when to show Happy Telex as paused (SPEC 6, rule 5).
final class InputSourceStatusTests: XCTestCase {
    func testLatinKeyboardLayoutIsActive() {
        let s = InputSourceStatus(type: "TISTypeKeyboardLayout", asciiCapable: true, name: "ABC")
        XCTAssertEqual(s, .active)
        XCTAssertFalse(s.isPaused)
        XCTAssertEqual(s.menuLines, [])
        XCTAssertEqual(s.toolTip, "Happy Telex")
    }

    func testAppleVietnameseTelexIsPaused() {
        // What this Mac reported in issue #36.
        let s = InputSourceStatus(type: "TISTypeKeyboardInputMode", asciiCapable: true, name: "Simple Telex")
        XCTAssertEqual(s, .pausedOtherInputSource(name: "Simple Telex"))
        XCTAssertTrue(s.isPaused)
        XCTAssertEqual(s.menuLines.count, 3)
        XCTAssertTrue(s.menuLines[0].hasPrefix("Tạm dừng: đang dùng bộ gõ khác"))
        XCTAssertTrue(s.menuLines[1].contains("Simple Telex"))
        XCTAssertTrue(s.menuLines[2].contains("ABC"))
        XCTAssertTrue(s.toolTip.contains("Tạm dừng"))
    }

    func testNonLatinLayoutIsPaused() {
        // A keyboard layout that cannot type ASCII (Russian, Greek...).
        let s = InputSourceStatus(type: "TISTypeKeyboardLayout", asciiCapable: false, name: "Russian")
        XCTAssertTrue(s.isPaused)
    }

    func testOtherInputMethodIsPaused() {
        let s = InputSourceStatus(type: "TISTypeKeyboardInputMethodModeEnabled", asciiCapable: false, name: "Pinyin")
        XCTAssertTrue(s.isPaused)
    }

    func testUnknownSourceIsPausedWithoutName() {
        let s = InputSourceStatus(type: nil, asciiCapable: false, name: "  ")
        XCTAssertEqual(s, .pausedOtherInputSource(name: nil))
        XCTAssertEqual(s.menuLines.count, 2)
        XCTAssertFalse(s.menuLines.joined().contains("Current input source"))
    }
}
