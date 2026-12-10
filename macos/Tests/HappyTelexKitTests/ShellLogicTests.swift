import Foundation
import XCTest
@testable import HappyTelexKit

/// A fake text field: applies the injection steps the way an app would,
/// one backspace deleting one Unicode scalar (the engine writes NFC).
private struct Screen {
    var text: [Unicode.Scalar] = []
    var lastBoundary: Unicode.Scalar?

    mutating func apply(_ steps: [InjectionStep], original: Unicode.Scalar?) {
        for step in steps {
            switch step {
            case .backspace: if !text.isEmpty { text.removeLast() }
            case let .text(s): text.append(contentsOf: s.unicodeScalars)
            case let .lastBoundaryKey(s): text.append(s)
            case .originalKey: if let o = original { text.append(o) }
            }
        }
    }

    var string: String { String(String.UnicodeScalarView(text)) }
}

/// Feeds a line of keys like the event tap would. `⌫` is the Delete key.
private func type(_ keys: String, engine: CoreEngine, screen: inout Screen, mirror: inout WordMirror) {
    for ch in keys {
        let input: KeyInput
        if ch == "⌫" {
            input = .delete
        } else {
            input = KeyMap.classify(keyCode: ch == " " ? KeyCode.space : 0, modifiers: [], text: String(ch))
        }
        switch input {
        case let .key(k):
            let a = engine.feedKey(k)
            mirror.apply(a, typed: k)
            if a.kind == .passThrough { screen.text.append(k) } else { screen.apply(Injection.plan(a), original: k) }
        case let .boundary(b), let .boundaryThenReset(b):
            let a = engine.feedBoundary(b)
            mirror.applyBoundary(a, boundary: b)
            if a.kind == .passThrough { screen.text.append(b) } else { screen.apply(Injection.plan(a), original: b) }
        case .delete:
            let a = engine.feedDelete()
            mirror.apply(a, typed: nil)
            if a.kind == .passThrough { _ = screen.text.popLast() } else { screen.apply(Injection.plan(a), original: nil) }
        case .reset:
            engine.reset()
            mirror.reset()
        }
    }
}

private func typed(_ keys: String) -> String {
    let e = CoreEngine()!
    var screen = Screen()
    var mirror = WordMirror()
    type(keys, engine: e, screen: &screen, mirror: &mirror)
    return screen.string
}

final class EngineThroughShellTests: XCTestCase {
    func testTypesVietnameseAndEnglish() {
        XCTAssertEqual(typed("tooi cos meeting "), "tôi có meeting ")
    }

    func testIssueExamples() {
        XCTAssertEqual(typed("tooi queen "), "tôi quên ")
        // Known limit (#27): a name that is a valid syllable stays Vietnamese.
        XCTAssertEqual(typed("Lars "), "Lá ")
        // D35: doubling the last tone key types the name.
        XCTAssertEqual(typed("Larss "), "Lars ")
    }

    func testDeleteToggleOnLast() {
        XCTAssertEqual(typed("last "), "last ")
        XCTAssertEqual(typed("last ⌫"), "lát ")
        XCTAssertEqual(typed("last ⌫⌫"), "lát")
    }

    func testToggleAfterTabRetypesTheTabKey() {
        let e = CoreEngine()!
        _ = e.feedKey("l"); _ = e.feedKey("a"); _ = e.feedKey("s"); _ = e.feedKey("t")
        // At the start of a sentence `last` defaults to English (restored).
        XCTAssertEqual(e.feedBoundary("\t").kind, .replaceThenPass)
        let toggle = e.feedDelete()
        XCTAssertEqual(toggle.kind, .replace)
        // The tab is deleted with the word and retyped as the real Tab key.
        XCTAssertEqual(toggle.text, "át\t")
        XCTAssertEqual(Injection.plan(toggle).last, .lastBoundaryKey("\t"))
    }

    func testResetForgetsTheWord() {
        let e = CoreEngine()!
        _ = e.feedKey("l"); _ = e.feedKey("a"); _ = e.feedKey("s"); _ = e.feedKey("t")
        _ = e.feedBoundary("\t")
        e.reset()
        // No toggle after a reset: Delete is an ordinary delete.
        XCTAssertEqual(e.feedDelete(), .passThrough)
    }

    func testLearningReportsChangeOnceAndRoundTripsThroughTheFile() throws {
        let e = CoreEngine()!
        var screen = Screen()
        var mirror = WordMirror()
        XCTAssertNil(e.takeLearnedChange())
        // Two toggles of `last` to Vietnamese teach it (D32).
        type("last ⌫", engine: e, screen: &screen, mirror: &mirror)
        _ = e.takeLearnedChange()
        type(". last ⌫", engine: e, screen: &screen, mirror: &mirror)
        let list = try XCTUnwrap(e.takeLearnedChange())
        XCTAssertEqual(list, [LearnedWord(word: "last", reading: .vietnamese)])
        XCTAssertNil(e.takeLearnedChange(), "reported once")

        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString)
            .appendingPathComponent("learned-words.json")
        let store = LearnedStore(url: url)
        try store.save(list)
        XCTAssertEqual(store.load(), list)

        let fresh = CoreEngine()!
        XCTAssertEqual(fresh.loadLearned(store.load()), 1)
        var s2 = Screen()
        var m2 = WordMirror()
        type("last ", engine: fresh, screen: &s2, mirror: &m2)
        XCTAssertEqual(s2.string, "lát ")
        try? FileManager.default.removeItem(at: url.deletingLastPathComponent())
    }

    func testInvalidLearnedEntriesAreSkipped() {
        let e = CoreEngine()!
        let n = e.loadLearned([
            LearnedWord(word: "Last", reading: .vietnamese),
            LearnedWord(word: "", reading: .english),
            LearnedWord(word: "lát", reading: .vietnamese),
        ])
        XCTAssertEqual(n, 0)
    }

    func testDamagedFileIsEmpty() {
        XCTAssertNil(LearnedStore.decode(Data("not json".utf8)))
        XCTAssertNil(LearnedStore.decode(Data(#"{"version":2,"words":[]}"#.utf8)))
    }
}

final class KeyMapTests: XCTestCase {
    func testLettersDigitsAndBoundaries() {
        XCTAssertEqual(KeyMap.classify(keyCode: 0, modifiers: [], text: "a"), .key("a"))
        XCTAssertEqual(KeyMap.classify(keyCode: 0, modifiers: [.shift], text: "A"), .key("A"))
        XCTAssertEqual(KeyMap.classify(keyCode: 18, modifiers: [], text: "1"), .key("1"))
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.space, modifiers: [], text: " "), .boundary(" "))
        XCTAssertEqual(KeyMap.classify(keyCode: 47, modifiers: [], text: "."), .boundary("."))
        XCTAssertEqual(KeyMap.classify(keyCode: 19, modifiers: [.shift], text: "@"), .boundary("@"))
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.returnKey, modifiers: [], text: "\r"), .boundary("\n"))
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.returnKey, modifiers: [.shift], text: "\r"), .boundary("\n"))
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.tab, modifiers: [], text: "\t"), .boundary("\t"))
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.tab, modifiers: [.shift], text: "\t"), .boundaryThenReset("\t"))
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.delete, modifiers: [], text: "\u{8}"), .delete)
    }

    func testShortcutsAndCursorKeysReset() {
        XCTAssertEqual(KeyMap.classify(keyCode: 9, modifiers: [.command], text: "v"), .reset)
        XCTAssertEqual(KeyMap.classify(keyCode: 0, modifiers: [.control], text: "a"), .reset)
        XCTAssertEqual(KeyMap.classify(keyCode: 14, modifiers: [.option], text: "´"), .reset)
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.delete, modifiers: [.option], text: "\u{8}"), .reset)
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.returnKey, modifiers: [.command], text: "\r"), .reset)
        for code in [KeyCode.left, KeyCode.right, KeyCode.up, KeyCode.down, KeyCode.home, KeyCode.end,
                     KeyCode.pageUp, KeyCode.pageDown, KeyCode.forwardDelete, KeyCode.escape] {
            XCTAssertEqual(KeyMap.classify(keyCode: code, modifiers: [], text: ""), .reset)
        }
        XCTAssertEqual(KeyMap.classify(keyCode: 122, modifiers: [], text: "\u{F704}"), .reset) // F1
        XCTAssertEqual(KeyMap.classify(keyCode: 0, modifiers: [], text: ""), .reset)
        XCTAssertEqual(KeyMap.classify(keyCode: 0, modifiers: [], text: "ab"), .reset)
    }
}

final class InjectionTests: XCTestCase {
    func testOrderIsBackspacesTextThenTheKey() {
        let a = EngineAction(kind: .replaceThenPass, backspaces: 2, text: "ab")
        XCTAssertEqual(Injection.plan(a), [.backspace, .backspace, .text("ab"), .originalKey])
        XCTAssertEqual(Injection.plan(.passThrough), [])
        let r = EngineAction(kind: .replace, backspaces: 1, text: "ô")
        XCTAssertEqual(Injection.plan(r), [.backspace, .text("ô")])
    }

    func testEnterAndTabInsideTextBecomeRealKeys() {
        let a = EngineAction(kind: .replace, backspaces: 3, text: "át\n")
        XCTAssertEqual(Injection.plan(a), [.backspace, .backspace, .backspace, .text("át"), .lastBoundaryKey("\n")])
    }
}

final class FocusGuardTests: XCTestCase {
    private let field: AnyHashable = "field-1"
    private let other: AnyHashable = "field-2"

    private func snap(_ el: AnyHashable?, _ sel: Int?, _ tail: String?) -> FocusSnapshot {
        FocusSnapshot(element: el, selectionLength: sel, textBeforeCaret: tail)
    }

    func testTogglesWhenSameFieldAndTextMatches() {
        // TextEdit: Tab or Enter inserted in the same document.
        XCTAssertTrue(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, "last\t"), expected: "last\t"))
        XCTAssertTrue(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, "lát\n"), expected: "lát\n"))
    }

    func testTabIntoAnotherFieldWithText() {
        // Browser: Tab moved to field 2 and selected its text.
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(other, 12, nil), expected: "last\t"))
        // Even if field 2 happened to end with the same text.
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(other, 0, "last\t"), expected: "last\t"))
    }

    func testEnterSentTheMessageInTheSameField() {
        // Chat app: same field, now empty (caret at 0, no text before it).
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, nil), expected: "last\n"))
        // Or showing other text.
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, "list\n"), expected: "last\n"))
    }

    func testAnyMissingAnswerMeansNoToggle() {
        XCTAssertFalse(FocusGuard.toggleAllowed(before: nil, after: snap(field, 0, "last\t"), expected: "last\t"))
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: nil, expected: "last\t"))
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(nil, 0, "last\t"), expected: "last\t"))
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, nil, "last\t"), expected: "last\t"))
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, nil), expected: "last\t"))
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, "last\t"), expected: nil))
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, "last\t"), expected: ""))
    }

    func testSelectionOrDifferentNormalisationMeansNoToggle() {
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 3, "last\t"), expected: "last\t"))
        // Same letters stored decomposed: not ours to edit.
        XCTAssertFalse(FocusGuard.toggleAllowed(before: field, after: snap(field, 0, "la\u{301}t\t"), expected: "lát\t"))
    }
}

final class WordMirrorTests: XCTestCase {
    func testTracksTheWordAsShown() {
        let e = CoreEngine()!
        var screen = Screen()
        var m = WordMirror()
        type("tooi", engine: e, screen: &screen, mirror: &m)
        XCTAssertEqual(String(String.UnicodeScalarView(m.word)), "tôi")
        let a = e.feedBoundary("\t")
        m.applyBoundary(a, boundary: "\t")
        XCTAssertEqual(m.lastWordAndBoundary, "tôi\t")
        m.reset()
        XCTAssertNil(m.lastWordAndBoundary)
    }

    func testRestoredWordIsMirrored() {
        let e = CoreEngine()!
        var screen = Screen()
        var m = WordMirror()
        type("last", engine: e, screen: &screen, mirror: &m)
        let a = e.feedBoundary("\n")
        m.applyBoundary(a, boundary: "\n")
        screen.apply(Injection.plan(a), original: "\n")
        XCTAssertEqual(m.lastWordAndBoundary, "last\n")
    }

    func testLosesTrackSafely() {
        var m = WordMirror()
        m.apply(EngineAction(kind: .replace, backspaces: 3, text: "x"), typed: nil)
        m.applyBoundary(.passThrough, boundary: " ")
        XCTAssertNil(m.lastWordAndBoundary)
    }
}
