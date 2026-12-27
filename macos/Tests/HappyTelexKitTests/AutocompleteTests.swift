import XCTest
@testable import HappyTelexKit

/// A fake browser address bar (D52): after every letter that reaches it, it
/// fills in a suggestion and selects it, like Chrome's inline autocomplete.
/// A Delete with a selection removes only the selection; a typed character
/// replaces the selection.
private struct AddressBar {
    var text: [Unicode.Scalar] = []
    var selected = 0 // selected scalars at the end of `text`
    let suggestion: [Unicode.Scalar] = Array("xample.com".unicodeScalars)

    mutating func typeChar(_ c: Unicode.Scalar, suggest: Bool) {
        text.removeLast(selected)
        selected = 0
        text.append(c)
        if suggest {
            text.append(contentsOf: suggestion)
            selected = suggestion.count
        }
    }

    mutating func backspace() {
        if selected > 0 {
            text.removeLast(selected)
            selected = 0
        } else if !text.isEmpty {
            text.removeLast()
        }
    }

    /// What Accessibility reports, in UTF-16 units.
    var selectionStart: Int { String(String.UnicodeScalarView(text.dropLast(selected))).utf16.count }
    var selectionLength: Int { String(String.UnicodeScalarView(text.suffix(selected))).utf16.count }
    var fieldLength: Int { String(String.UnicodeScalarView(text)).utf16.count }

    /// The text without the suggestion.
    var typed: String { String(String.UnicodeScalarView(text.dropLast(selected))) }
}

/// Types letters and spaces into the fake address bar through the engine and the
/// injection plan, as `Shell` does. `guarded` turns on the D52 check.
private func typeInAddressBar(_ keys: String, guarded: Bool) -> String {
    let engine = CoreEngine()!
    var bar = AddressBar()
    for ch in keys.unicodeScalars {
        let a = ch == " " ? engine.feedBoundary(ch) : engine.feedKey(ch)
        if a.kind == .passThrough {
            bar.typeChar(ch, suggest: true)
            continue
        }
        let clear = guarded && a.backspaces > 0 && AutocompleteGuard.clearSelectionFirst(
            selectionStart: bar.selectionStart, selectionLength: bar.selectionLength, fieldLength: bar.fieldLength
        )
        for step in Injection.plan(a, clearSelectionFirst: clear) {
            switch step {
            case .backspace: bar.backspace()
            case let .text(s):
                for c in s.unicodeScalars { bar.typeChar(c, suggest: false) }
            case .originalKey: bar.typeChar(ch, suggest: true)
            case .lastBoundaryKey: XCTFail("no toggle expected")
            }
        }
    }
    return bar.typed
}

final class AutocompleteTests: XCTestCase {
    func testWithoutTheCheckTheSuggestionEatsTheDelete() {
        // The bug as reported in Chrome (D52).
        XCTAssertEqual(typeInAddressBar("hoom ", guarded: false), "hoôm ")
        XCTAssertEqual(typeInAddressBar("car ", guarded: false), "caả ")
    }

    func testWithTheCheckCorrectionsLandOnTheLetters() {
        XCTAssertEqual(typeInAddressBar("hoom ", guarded: true), "hôm ")
        XCTAssertEqual(typeInAddressBar("car ", guarded: true), "cả ")
        XCTAssertEqual(typeInAddressBar("tooi ", guarded: true), "tôi ")
        XCTAssertEqual(typeInAddressBar("vieetj ", guarded: true), "việt ")
    }

    func testOnlyASelectionReachingTheEndCounts() {
        XCTAssertTrue(AutocompleteGuard.clearSelectionFirst(selectionStart: 2, selectionLength: 27, fieldLength: 29))
        // A selection in the middle is the user's own: never delete more.
        XCTAssertFalse(AutocompleteGuard.clearSelectionFirst(selectionStart: 2, selectionLength: 3, fieldLength: 29))
        XCTAssertFalse(AutocompleteGuard.clearSelectionFirst(selectionStart: 3, selectionLength: 0, fieldLength: 3))
        // No answer, or part of one: nothing changes.
        XCTAssertFalse(AutocompleteGuard.clearSelectionFirst(selectionStart: nil, selectionLength: 27, fieldLength: 29))
        XCTAssertFalse(AutocompleteGuard.clearSelectionFirst(selectionStart: 2, selectionLength: nil, fieldLength: 29))
        XCTAssertFalse(AutocompleteGuard.clearSelectionFirst(selectionStart: 2, selectionLength: 27, fieldLength: nil))
        XCTAssertFalse(AutocompleteGuard.clearSelectionFirst(selectionStart: -1, selectionLength: 30, fieldLength: 29))
    }

    func testPlanAddsOneDeleteOnlyToCorrectionsThatDelete() {
        let r = EngineAction(kind: .replace, backspaces: 1, text: "ô")
        XCTAssertEqual(Injection.plan(r, clearSelectionFirst: true), [.backspace, .backspace, .text("ô")])
        let insert = EngineAction(kind: .replace, backspaces: 0, text: "ư")
        XCTAssertEqual(Injection.plan(insert, clearSelectionFirst: true), [.text("ư")])
        XCTAssertEqual(Injection.plan(.passThrough, clearSelectionFirst: true), [])
    }

    func testChromeIsInTheBrowserList() {
        XCTAssertTrue(AutocompleteGuard.browsers.contains("com.google.Chrome"))
        XCTAssertFalse(AutocompleteGuard.browsers.contains("com.apple.TextEdit"))
    }
}
