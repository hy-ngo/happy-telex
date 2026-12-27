package dev.gethappy.happytelex

import android.content.Context
import android.content.SharedPreferences
import dev.gethappy.happytelex.core.LearnedCodec
import dev.gethappy.happytelex.core.LearnedWord

/**
 * The learned-words list (SPEC, Learning): the only typing data the app
 * keeps, on this phone only (backups are off in the manifest). Words and
 * their preferred form, never what was typed around them.
 */
class LearnedStore(context: Context) {
    val prefs: SharedPreferences = context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)
    private var lastWritten: String? = null

    fun load(): List<LearnedWord> = LearnedCodec.decode(prefs.getString(KEY, null))

    fun save(words: List<LearnedWord>) {
        val text = LearnedCodec.encode(words)
        lastWritten = text
        prefs.edit().putString(KEY, text).apply()
    }

    fun clear() = save(emptyList())

    /** Forgets one word and keeps the others. */
    fun remove(word: String) = save(load().filter { it.word != word })

    /** True when the stored list is the one this instance wrote last. */
    fun isOwnWrite(): Boolean = prefs.getString(KEY, null) == lastWritten

    companion object {
        private const val FILE = "learned_words"
        const val KEY = "list"
    }
}
