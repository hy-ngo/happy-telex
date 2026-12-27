/// Editing the learned list from the menu (D32: "editing or clearing from
/// the menu is the shell loading an edited or empty list"). Everything goes
/// through the engine, so the engine's rules (no duplicates, no entries that
/// change nothing) apply, and what is saved is what the engine kept.
public enum LearnedEditing {
    /// Removes `word` from the engine's list and returns the list to save.
    /// Main thread only, like every other engine call (D33).
    public static func remove(_ word: String, in engine: CoreEngine) -> [LearnedWord] {
        let edited = engine.learnedList().filter { $0.word != word }
        engine.loadLearned(edited)
        return engine.learnedList()
    }

    /// Empties the engine's list and returns the (empty) list to save.
    public static func clear(in engine: CoreEngine) -> [LearnedWord] {
        engine.loadLearned([])
        return engine.learnedList()
    }

    /// How the word looks in its preferred form, for the menu: the word
    /// itself for English, its Telex output for Vietnamese (`last` gives
    /// "lát"). Uses its own scratch engine, never the typing engine, so
    /// the user's current word is not disturbed.
    ///
    /// Inside a word the engine may show the English keys (D82), so the scratch
    /// engine learns this one word and types it with a space after it.
    public static func preferredForm(of word: LearnedWord, scratch: CoreEngine) -> String {
        guard word.reading == .vietnamese else { return word.word }
        scratch.reset()
        scratch.loadLearned([word])
        var mirror = WordMirror()
        for s in word.word.unicodeScalars {
            mirror.apply(scratch.feedKey(s), typed: s)
        }
        mirror.applyBoundary(scratch.feedBoundary(" "), boundary: " ")
        scratch.reset()
        guard let shown = mirror.lastWordAndBoundary else { return word.word }
        return String(shown.dropLast())
    }
}
