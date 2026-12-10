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
    public static func plan(_ action: EngineAction) -> [InjectionStep] {
        if action.kind == .passThrough { return [] }
        var steps = [InjectionStep](repeating: .backspace, count: action.backspaces)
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
/// before a Delete toggle after Enter or Tab, that the text before the caret
/// is still the word the engine typed. Held in memory only, at most one word
/// plus its boundary, and cleared on every reset. Never logged or stored.
public struct WordMirror {
    /// Scalars of the current word as shown.
    public private(set) var word: [Unicode.Scalar] = []
    /// Word and boundary as shown right after the last boundary, or nil when
    /// the shell cannot vouch for them.
    public private(set) var lastWordAndBoundary: String?
    /// False once the mirror lost track (a delete past its start, an
    /// overlong word). Stays false until the next boundary or reset.
    public private(set) var valid = true

    static let maxScalars = 40

    public init() {}

    public mutating func reset() {
        word.removeAll(keepingCapacity: true)
        lastWordAndBoundary = nil
        valid = true
    }

    /// A key was handled with `action`. `typed` is the scalar the key itself
    /// types when it reaches the app (nil for Delete).
    public mutating func apply(_ action: EngineAction, typed: Unicode.Scalar?) {
        lastWordAndBoundary = nil
        if action.kind != .passThrough {
            deleteScalars(action.backspaces)
            for s in action.text.unicodeScalars { append(s) }
        }
        if action.kind != .replace {
            if let t = typed { append(t) } else { deleteScalars(1) }
        }
    }

    /// A boundary was handled with `action`; the boundary key reaches the app.
    public mutating func applyBoundary(_ action: EngineAction, boundary: Unicode.Scalar) {
        if action.kind != .passThrough {
            deleteScalars(action.backspaces)
            for s in action.text.unicodeScalars { append(s) }
        }
        if valid && !word.isEmpty {
            var s = String(String.UnicodeScalarView(word))
            s.unicodeScalars.append(boundary)
            lastWordAndBoundary = s
        } else {
            lastWordAndBoundary = nil
        }
        word.removeAll(keepingCapacity: true)
        valid = true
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
