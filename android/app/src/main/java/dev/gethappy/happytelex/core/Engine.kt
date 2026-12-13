package dev.gethappy.happytelex.core

/** What the keyboard must do for one key (`HtAction` in core/include/happy_telex.h). */
data class EngineAction(val kind: Kind, val backspaces: Int, val text: String) {
    enum class Kind {
        /** Type the key itself. */
        PASS_THROUGH,

        /** Delete [backspaces] characters, type [text], do not type the key. */
        REPLACE,

        /** Delete [backspaces] characters, type [text], then type the key. */
        REPLACE_THEN_PASS,
    }

    companion object {
        val PASS = EngineAction(Kind.PASS_THROUGH, 0, "")
    }
}

/** One learned word (SPEC, Learning). The only typing data ever stored. */
data class LearnedWord(val word: String, val reading: Reading) {
    enum class Reading { ENGLISH, VIETNAMESE }
}

/**
 * The Telex engine as the keyboard sees it. [NativeEngine] is the real one
 * (the Rust core through JNI); tests use a fake.
 */
interface Engine {
    /** A letter or digit, as a Unicode code point. */
    fun feedKey(codePoint: Int): EngineAction

    /** Space, punctuation or Enter (`\n`). */
    fun feedBoundary(codePoint: Int): EngineAction

    /** The Delete (backspace) key. */
    fun feedDelete(): EngineAction

    /**
     * Which key a tap near a key's edge means (D74): [codePoints] holds the
     * key under the finger, then the keys across the edge, nearest first.
     * Returns an index into it and changes nothing.
     */
    fun chooseKey(codePoints: IntArray): Int

    /** Forget the word and sentence context (SPEC 6, rule 1). Keeps learned words. */
    fun reset()

    /** Replaces the learned list. Returns how many words the engine kept. */
    fun loadLearned(words: List<LearnedWord>): Int

    /** The whole learned list once after learning changed it, else null. */
    fun takeLearnedChange(): List<LearnedWord>?
}

/** Used when the native library cannot be loaded: every key types itself. */
object PassiveEngine : Engine {
    override fun feedKey(codePoint: Int) = EngineAction.PASS
    override fun feedBoundary(codePoint: Int) = EngineAction.PASS
    override fun feedDelete() = EngineAction.PASS
    override fun chooseKey(codePoints: IntArray) = 0
    override fun reset() {}
    override fun loadLearned(words: List<LearnedWord>) = 0
    override fun takeLearnedChange(): List<LearnedWord>? = null
}

/**
 * The learned list as text, for saving: one word per line, `word<TAB>E` or
 * `word<TAB>V`. The same text crosses the JNI boundary.
 */
object LearnedCodec {
    fun encode(words: List<LearnedWord>): String = buildString {
        for (w in words) {
            append(w.word)
            append('\t')
            append(if (w.reading == LearnedWord.Reading.VIETNAMESE) 'V' else 'E')
            append('\n')
        }
    }

    /** Lines that are not a lowercase ASCII word and a reading are skipped. */
    fun decode(text: String?): List<LearnedWord> {
        if (text.isNullOrEmpty()) return emptyList()
        val out = ArrayList<LearnedWord>()
        for (line in text.split('\n')) {
            val parts = line.split('\t')
            if (parts.size != 2) continue
            val word = parts[0]
            if (word.isEmpty() || word.length > MAX_WORD_BYTES || !word.all { it in 'a'..'z' }) continue
            val reading = when (parts[1]) {
                "V" -> LearnedWord.Reading.VIETNAMESE
                "E" -> LearnedWord.Reading.ENGLISH
                else -> continue
            }
            out.add(LearnedWord(word, reading))
        }
        return out
    }

    /** `HT_MAX_WORD_BYTES`. */
    const val MAX_WORD_BYTES = 32
}
