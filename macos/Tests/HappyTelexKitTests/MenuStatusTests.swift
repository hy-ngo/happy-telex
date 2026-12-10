import XCTest
@testable import HappyTelexKit

/// D51: the on/off switch in the menu.
final class MenuStatusTests: XCTestCase {
    func testOnAndActiveIsNotDimmed() {
        let s = MenuStatus()
        XCTAssertFalse(s.isDimmed)
        XCTAssertEqual(s.menuLines, [])
        XCTAssertEqual(s.toolTip, "happyTelex")
    }

    func testOffDimsAndSaysSo() {
        let s = MenuStatus(turnedOff: true)
        XCTAssertTrue(s.isDimmed)
        XCTAssertEqual(s.menuLines, ["happyTelex đang tắt"])
        XCTAssertTrue(s.toolTip.contains("Đang tắt"))
    }

    func testOffWinsOverAnotherInputSource() {
        let s = MenuStatus(turnedOff: true, input: .pausedOtherInputSource(name: "Simple Telex"))
        XCTAssertTrue(s.isDimmed)
        XCTAssertEqual(s.menuLines, ["happyTelex đang tắt"])
    }

    func testOnWithAnotherInputSourceShowsThePauseLines() {
        let s = MenuStatus(input: .pausedOtherInputSource(name: "Simple Telex"))
        XCTAssertTrue(s.isDimmed)
        XCTAssertTrue(s.menuLines[0].hasPrefix("Tạm dừng"))
    }

    func testSwitchTitle() {
        XCTAssertEqual(MenuStatus.switchTitle, "Bật happyTelex")
    }
}
