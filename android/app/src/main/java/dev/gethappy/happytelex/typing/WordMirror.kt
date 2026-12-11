package dev.gethappy.happytelex.typing

import dev.gethappy.happytelex.core.EngineAction

/**
 * The keyboard's own copy of what the current word looks like on screen,
 * built only from the keys it typed and the corrections it made. Used to
 * check, before a Delete toggle, that the text before the cursor is still
 * the word and boundary the engine typed (D36 after Enter, D40 after any
 * boundary). Held in memory only, at most one word plus its boundary, and
 * cleared on every reset. Never logged or stored.
 *
 * Same behaviour as `WordMirror` in the Mac shell
 * (macos/Sources/HappyTelexKit/Injection.swift).
 */
class WordMirror {
    /** Code points as shown, from the start of the current word to the cursor. */
    private val word = ArrayList<Int>()

    /** Word and boundary as shown, right after a boundary or a toggle, or null. */
    var lastWordAndBoundary: String? = null
        private set

    /** False once the mirror lost track; stays false until the next boundary or reset. */
    var valid = true
        private set

    /** True while [word] ends with the boundary of a decided word. */
    private var afterBoundary = false

    fun reset() {
        word.clear()
        lastWordAndBoundary = null
        valid = true
        afterBoundary = false
    }

    /** A key was handled with [action]. [typed] is the code point the key types (null for Delete). */
    fun apply(action: EngineAction, typed: Int?) {
        lastWordAndBoundary = null
        val wasAfterBoundary = afterBoundary
        afterBoundary = false
        if (wasAfterBoundary && typed != null) {
            // A letter after a boundary starts a new word.
            word.clear()
            valid = true
        }
        if (action.kind != EngineAction.Kind.PASS_THROUGH) {
            deleteCodePoints(action.backspaces)
            action.text.codePoints().forEach { append(it) }
        }
        if (action.kind != EngineAction.Kind.REPLACE) {
            if (typed != null) {
                append(typed)
            } else if (word.isNotEmpty()) {
                deleteCodePoints(1)
            }
        } else if (typed == null && wasAfterBoundary && valid && word.isNotEmpty()) {
            // A toggle: it deleted the word and its boundary and typed the
            // other form and the boundary again (D13, D38).
            lastWordAndBoundary = text()
            afterBoundary = true
        }
    }

    /** A boundary was handled with [action]; the boundary itself is typed too. */
    fun applyBoundary(action: EngineAction, boundary: Int) {
        if (afterBoundary) {
            // Two boundaries in a row: no word before this one.
            word.clear()
            valid = true
        }
        if (action.kind != EngineAction.Kind.PASS_THROUGH) {
            deleteCodePoints(action.backspaces)
            action.text.codePoints().forEach { append(it) }
        }
        if (valid && word.isNotEmpty()) append(boundary)
        if (valid && word.size > 1) {
            lastWordAndBoundary = text()
            afterBoundary = true
        } else {
            lastWordAndBoundary = null
            word.clear()
            valid = true
            afterBoundary = false
        }
    }

    private fun text(): String = buildString { word.forEach { appendCodePoint(it) } }

    private fun append(c: Int) {
        if (word.size >= MAX_CODE_POINTS) {
            valid = false
            return
        }
        word.add(c)
    }

    private fun deleteCodePoints(n: Int) {
        if (n > word.size) {
            valid = false
            word.clear()
            return
        }
        repeat(n) { word.removeAt(word.size - 1) }
    }

    companion object {
        const val MAX_CODE_POINTS = 40
    }
}
