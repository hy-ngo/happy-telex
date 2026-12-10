/// One synthetic event the shell posts, in order.
public enum InjectionStep: Equatable {
    /// One Delete (backspace) key press.
    case backspace
    /// Type this text as Unicode (one character per key press).
    case text(String)
    /// Re-post the boundary key the user pressed for the previous word, with
    /// its modifiers (used when a toggle retypes Enter or Tab: a typed `\n`
    /// is not the same as the Return key, and Shift+Return must stay so).
    case lastBoundaryKey(Unicode.Scalar)
    /// Re-post the key the user just pressed, after everything above.
    case originalKey
}

public enum Injection {
    /// Turns an engine action into the events to post. Empty for
    /// pass-through: the original key goes on untouched.
    ///
    /// SPEC 6, rule 2: for `replaceThenPass` the original key is swallowed
    /// and re-posted last, so the correction is always before it.
    ///
    /// `clearSelectionFirst` (D52) adds one Delete before a correction that
    /// deletes, to remove an autocomplete suggestion the app has selected.
    public static func plan(_ action: EngineAction, clearSelectionFirst: Bool = false) -> [InjectionStep] {
        if action.kind == .passThrough { return [] }
        let extra = (clearSelectionFirst && action.backspaces > 0) ? 1 : 0
        var steps = [InjectionStep](repeating: .backspace, count: action.backspaces + extra)
        var run = ""
        for ch in action.text.unicodeScalars {
            if ch == "\n" || ch == "\t" {
                if !run.isEmpty { steps.append(.text(run)); run = "" }
                steps.append(.lastBoundaryKey(ch))
            } else {
                run.unicodeScalars.append(ch)
            }
        }
        if !run.isEmpty { steps.append(.text(run)) }
        if action.kind == .replaceThenPass { steps.append(.originalKey) }
        return steps
    }
}

/// The shell's own copy of what the current word looks like on screen, built
/// only from the keys it passed and the text it injected. Used to check,
/// before a Delete toggle, that the text before the caret is still the word
/// and boundary the engine typed (D36 after Enter and Tab, D40 after any
/// boundary). Held in memory only, at most one word plus its boundary, and
/// cleared on every reset. Never logged or stored.
///
/// After a boundary the mirror keeps the word with its boundary, so it can
/// follow a toggle (which deletes and retypes both), the plain Delete after
/// it, and the Space that reopens the toggle (D38). The next letter starts a
/// new word, as it does in the engine.
public struct WordMirror {
    /// Scalars as shown, from the start of the current word to the caret.
    /// Right after a boundary this is the last word and its boundary.
    public private(set) var word: [Unicode.Scalar] = []
    /// Word and boundary as shown, right after a boundary or a toggle, or
    /// nil when the shell cannot vouch for them.
    public private(set) var lastWordAndBoundary: String?
    /// False once the mirror lost track (a delete past its start, an
    /// overlong word). Stays false until the next boundary or reset.
    public private(set) var valid = true
    /// True while `word` ends with the boundary of a decided word: the next
    /// Delete may be a toggle, the next letter starts a new word.
    private var afterBoundary = false

    static let maxScalars = 40

    public init() {}

    public mutating func reset() {
        word.removeAll(keepingCapacity: true)
        lastWordAndBoundary = nil
        valid = true
        afterBoundary = false
    }

    /// A key was handled with `action`. `typed` is the scalar the key itself
    /// types when it reaches the app (nil for Delete).
    public mutating func apply(_ action: EngineAction, typed: Unicode.Scalar?) {
        lastWordAndBoundary = nil
        let wasAfterBoundary = afterBoundary
        afterBoundary = false
        if wasAfterBoundary && typed != nil {
            // A letter after a boundary starts a new word.
            word.removeAll(keepingCapacity: true)
            valid = true
        }
        if action.kind != .passThrough {
            deleteScalars(action.backspaces)
            for s in action.text.unicodeScalars { append(s) }
        }
        if action.kind != .replace {
            if let t = typed {
                append(t)
            } else if !word.isEmpty {
                deleteScalars(1)
            }
            // A Delete with no word removes text the mirror never claimed;
            // the next word starts fresh and is still tracked.
        } else if typed == nil && wasAfterBoundary && valid && !word.isEmpty {
            // A toggle: it deleted the word and its boundary and typed the
            // other form and the boundary again (D13, D38).
            lastWordAndBoundary = String(String.UnicodeScalarView(word))
            afterBoundary = true
        }
    }

    /// A boundary was handled with `action`; the boundary key reaches the app.
    public mutating func applyBoundary(_ action: EngineAction, boundary: Unicode.Scalar) {
        if afterBoundary {
            // Two boundaries in a row: no word before this one.
            word.removeAll(keepingCapacity: true)
            valid = true
        }
        if action.kind != .passThrough {
            deleteScalars(action.backspaces)
            for s in action.text.unicodeScalars { append(s) }
        }
        if valid && !word.isEmpty {
            append(boundary)
        }
        if valid && word.count > 1 {
            lastWordAndBoundary = String(String.UnicodeScalarView(word))
            afterBoundary = true
        } else {
            lastWordAndBoundary = nil
            word.removeAll(keepingCapacity: true)
            valid = true
            afterBoundary = false
        }
    }

    private mutating func append(_ s: Unicode.Scalar) {
        guard word.count < Self.maxScalars else { valid = false; return }
        word.append(s)
    }

    private mutating func deleteScalars(_ n: Int) {
        if n > word.count { valid = false; word.removeAll(keepingCapacity: true); return }
        word.removeLast(n)
    }
}
