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

/// The text before the caret as Accessibility would report it, `tailLength`
/// UTF-16 units (or all of it when there is less).
private func snapshot(of screen: Screen, tailLength: Int) -> FocusSnapshot {
    let units = Array(screen.string.utf16)
    let tail = String(decoding: units.suffix(tailLength), as: UTF16.self)
    return FocusSnapshot(element: "field", selectionLength: 0, textBeforeCaret: tail)
}

/// Feeds a line of keys like the event tap would. `⌫` is the Delete key.
/// With `guarded`, a Delete right after a boundary first runs the D40 check
/// against the fake screen, as `Shell` does.
private func type(_ keys: String, engine: CoreEngine, screen: inout Screen, mirror: inout WordMirror,
                  guarded: Bool = false) {
    for ch in keys {
        if guarded, ch == "⌫", let expected = mirror.lastWordAndBoundary {
            let snap = snapshot(of: screen, tailLength: expected.utf16.count)
            if !FocusGuard.toggleAllowedAfterBoundary(snapshot: snap, expected: expected) {
                engine.reset()
                mirror.reset()
            }
        }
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
        // D82, D83: Vietnamese and English are both right before the space.
        XCTAssertEqual(typed("chuyeern ddoori"), "chuyển đổi")
        XCTAssertEqual(typed("what is"), "what is")
        // D84: a space fixes one wrong key.
        XCTAssertEqual(typed("reqyest khpong james "), "request không james ")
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
        // At the start of a sentence `last` defaults to English: as typed.
        XCTAssertEqual(e.feedBoundary("\t"), .passThrough)
        let toggle = e.feedDelete()
        XCTAssertEqual(toggle.kind, .replace)
        // The tab is deleted with the word and retyped as the real Tab key.
        XCTAssertEqual(toggle.text, "át\t")
        XCTAssertEqual(Injection.plan(toggle).last, .lastBoundaryKey("\t"))
    }

    /// D81: Cmd+Enter corrects the last word, then sends.
    func testCommandEnterCorrectsTheWordBeforeTheKey() {
        for code in [KeyCode.returnKey, KeyCode.keypadEnter] {
            for m: Modifiers in [[.command], [.command, .shift]] {
                XCTAssertEqual(KeyMap.classify(keyCode: code, modifiers: m, text: "\r"), .boundaryThenReset("\n"))
            }
        }
        let e = CoreEngine()!
        // The screen shows "mêt" before the boundary.
        for s in "meet".unicodeScalars { _ = e.feedKey(s) }
        XCTAssertEqual(
            Injection.plan(e.feedBoundary("\n")),
            [InjectionStep](repeating: .backspace, count: 2) + [.text("eet"), .originalKey])
        // Nothing to correct: the key passes untouched.
        XCTAssertEqual(Injection.plan(e.feedBoundary("\n")), [])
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
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.returnKey, modifiers: [.control], text: "\r"), .reset)
        XCTAssertEqual(KeyMap.classify(keyCode: KeyCode.returnKey, modifiers: [.command, .option], text: "\r"), .reset)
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

/// D40, issue #44: macOS autocorrect changed a word after Happy Telex typed
/// it; the toggle must not delete what it did not type.
final class AutocorrectGuardTests: XCTestCase {
    /// macOS autocorrect replacing the last word before the boundary.
    private func autocorrect(_ screen: inout Screen, from: String, to: String) {
        let s = screen.string
        XCTAssertTrue(s.hasSuffix(from + " "), "screen is \(s)")
        screen.text = Array((String(s.dropLast(from.count + 1)) + to + " ").unicodeScalars)
    }

    func testTheBugWithoutTheCheck() {
        // What issue #44 saw: "đi bú " became "đi ú ".
        let e = CoreEngine()!
        var screen = Screen(), m = WordMirror()
        type("ddi bus ", engine: e, screen: &screen, mirror: &m)
        XCTAssertEqual(screen.string, "đi bus ")
        autocorrect(&screen, from: "bus", to: "bú")
        type("⌫", engine: e, screen: &screen, mirror: &m)
        XCTAssertEqual(screen.string, "đi ú ")
    }

    func testChangedWordMakesDeleteOrdinary() {
        let e = CoreEngine()!
        var screen = Screen(), m = WordMirror()
        type("ddi bus ", engine: e, screen: &screen, mirror: &m, guarded: true)
        autocorrect(&screen, from: "bus", to: "bú")
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi bú")
        // The word was forgotten: a second Delete is ordinary too.
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi b")
    }

    func testChangedWordAtTheStartOfTheField() {
        // Fewer characters before the caret than Happy Telex typed.
        let e = CoreEngine()!
        var screen = Screen(), m = WordMirror()
        type("bus ", engine: e, screen: &screen, mirror: &m, guarded: true)
        autocorrect(&screen, from: "bus", to: "bú")
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "bú")
    }

    func testWordTypedAfterDeletingOtherTextIsChecked() {
        // A Delete before the word (removing older text) must not stop the
        // check for the word typed after it.
        let e = CoreEngine()!
        var screen = Screen(text: Array("abc ".unicodeScalars)), m = WordMirror()
        type("⌫⌫⌫⌫ddi bus ", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(m.lastWordAndBoundary, "bus ")
        autocorrect(&screen, from: "bus", to: "bú")
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi bú")
    }

    func testUnchangedWordStillToggles() {
        let e = CoreEngine()!
        var screen = Screen(), m = WordMirror()
        type("ddi bus ⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi bú ")
    }

    func testRepeatAfterTheCheck() {
        // D38 repeat, each Delete checked: last ⌫ lát ⌫ lát Space ⌫ last.
        let e = CoreEngine()!
        var screen = Screen(), m = WordMirror()
        type("last ⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "lát ")
        XCTAssertEqual(m.lastWordAndBoundary, "lát ")
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "lát")
        type(" ", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(m.lastWordAndBoundary, "lát ")
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "last ")
        type("⌫ ⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "lát ")
    }

    func testAutocorrectUndoingTheToggleStopsTheRepeat() {
        // The toggle typed "bus " and autocorrect turned it back into "bú ".
        let e = CoreEngine()!
        var screen = Screen(), m = WordMirror()
        type("ddi bus ⌫⌫ ⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi bus ")
        autocorrect(&screen, from: "bus", to: "bú")
        type("⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi bú")
        type(" ⌫", engine: e, screen: &screen, mirror: &m, guarded: true)
        XCTAssertEqual(screen.string, "đi bú")
    }

    func testDecision() {
        func snap(_ sel: Int?, _ text: String?) -> FocusSnapshot {
            FocusSnapshot(element: "f", selectionLength: sel, textBeforeCaret: text)
        }
        let g = FocusGuard.toggleAllowedAfterBoundary
        XCTAssertTrue(g(snap(0, "bus "), "bus "))
        XCTAssertFalse(g(snap(0, "bú "), "bus "))
        XCTAssertFalse(g(snap(0, " bú "), "bus "))
        XCTAssertFalse(g(snap(2, "bus "), "bus "))
        // Decomposed accents are not what the engine typed.
        XCTAssertFalse(g(snap(0, "bu\u{301} "), "bú "))
        // No answer, or the shell lost track: toggle as before D40.
        XCTAssertTrue(g(nil, "bus "))
        XCTAssertTrue(g(snap(nil, nil), "bus "))
        XCTAssertTrue(g(snap(0, nil), "bus "))
        XCTAssertTrue(g(snap(0, ""), "bus "))
        XCTAssertTrue(g(snap(0, "bus "), nil))
    }

    /// D72: editable areas of web pages keep the last space as U+00A0.
    func testANoBreakSpaceAfterTheWordIsASpace() {
        func ok(_ text: String) -> Bool {
            FocusGuard.toggleAllowedAfterBoundary(
                snapshot: FocusSnapshot(element: "f", selectionLength: 0, textBeforeCaret: text), expected: "bus ")
        }
        XCTAssertTrue(ok("bus\u{A0}"))
        XCTAssertFalse(ok("bú\u{A0}"))
        XCTAssertFalse(ok("us\u{A0}\u{A0}"))
        XCTAssertFalse(ok("bus\u{2003}"))
    }
}

final class WordMirrorTests: XCTestCase {
    func testMirrorMatchesTheScreenAfterEveryKey() {
        // Whenever the mirror vouches for a word, it is what is on screen.
        let lines = ["last ⌫⌫ ⌫⌫ ⌫", "tooi cos meeting ⌫", "last. ⌫⌫ ⌫", "car, ⌫x ⌫",
                     "ass ⌫⌫⌫x ", "max\t⌫⌫\t", "dd ⌫⌫a ⌫", "last  ⌫", "⌫⌫last ⌫", "ab⌫⌫⌫cd ⌫"]
        for line in lines {
            let e = CoreEngine()!
            var screen = Screen(), m = WordMirror()
            for ch in line {
                type(String(ch), engine: e, screen: &screen, mirror: &m)
                if let w = m.lastWordAndBoundary {
                    XCTAssertTrue(screen.string.hasSuffix(w), "\(line): mirror \(w), screen \(screen.string)")
                }
            }
        }
    }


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

/// D39, issue #42: repeated focus reports for the same field (Signal,
/// Electron) must not reset the word; a different field must.
final class FocusTrackerTests: XCTestCase {
    func testSameElementAgainIsNotAFocusChange() {
        var t = FocusTracker()
        XCTAssertTrue(t.report(AnyHashable("search field")))
        XCTAssertFalse(t.report(AnyHashable("search field")))
        XCTAssertFalse(t.report(AnyHashable("search field")))
    }

    func testDifferentElementIsAFocusChange() {
        var t = FocusTracker()
        XCTAssertTrue(t.report(AnyHashable("field A")))
        XCTAssertTrue(t.report(AnyHashable("field B")))
        XCTAssertTrue(t.report(AnyHashable("field A")))
    }

    func testFirstReportAfterAppSwitchAlwaysCounts() {
        var t = FocusTracker()
        XCTAssertTrue(t.report(AnyHashable("field")))
        t.forget()
        XCTAssertTrue(t.report(AnyHashable("field")))
    }

    func testRepeatedReportKeepsTheWordForTheToggle() {
        // What the shell does: reset only when the tracker says so.
        let engine = CoreEngine()!
        var t = FocusTracker()
        _ = t.report(AnyHashable("field"))
        for k in "last" { _ = engine.feedKey(k.unicodeScalars.first!) }
        if t.report(AnyHashable("field")) { engine.reset() }
        _ = engine.feedBoundary(" ")
        if t.report(AnyHashable("field")) { engine.reset() }
        let toggle = engine.feedDelete()
        XCTAssertEqual(toggle.kind, .replace)
        XCTAssertEqual(toggle.text, "át ")
    }
}

/// D39, issue #42: synthetic letters never use the key code of a letter key
/// the user is still holding.
final class InjectedKeyTests: XCTestCase {
    func testUsesAWhenNothingIsHeld() {
        XCTAssertEqual(InjectedKey.code { _ in false }, 0)
    }

    func testAvoidsTheHeldAKey() {
        XCTAssertEqual(InjectedKey.code { $0 == 0 }, 12)
    }

    func testAvoidsEveryHeldCandidate() {
        XCTAssertEqual(InjectedKey.code { $0 == 0 || $0 == 12 }, 6)
        XCTAssertEqual(InjectedKey.code { _ in true }, 6)
    }

    func testCandidatesAreLetterKeysOnly() {
        // A, Q, Z: never Delete, Return, Tab, Space or a cursor key.
        let special: Set<UInt16> = [
            KeyCode.returnKey, KeyCode.tab, KeyCode.space, KeyCode.delete,
            KeyCode.escape, KeyCode.keypadEnter, KeyCode.left, KeyCode.right,
            KeyCode.up, KeyCode.down,
        ]
        XCTAssertTrue(special.isDisjoint(with: InjectedKey.candidates))
        XCTAssertEqual(InjectedKey.candidates, [0, 12, 6])
    }
}
