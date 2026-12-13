package dev.gethappy.happytelex.typing

import dev.gethappy.happytelex.core.Engine
import dev.gethappy.happytelex.core.EngineAction
import dev.gethappy.happytelex.core.LearnedWord

/** The text field, as the keyboard can change it. The real one wraps an InputConnection. */
interface TextEditor {
    fun beginBatch()
    fun endBatch()

    /** Types [text] at the cursor, replacing any selection. */
    fun commit(text: String)

    /** Deletes [codePoints] characters before the cursor. */
    fun deleteBefore(codePoints: Int)

    /**
     * The Delete key as the user means it: removes the selection, or one
     * character before the cursor. Returns how many UTF-16 units it removed
     * before the cursor when nothing was selected (0 at the start of the
     * field), or -1 if it cannot tell.
     */
    fun deleteKey(selectionActive: Boolean): Int

    /**
     * The Enter key: a new line, or the field's own action (send, search,
     * next). Returns true if it typed a new line.
     */
    fun enter(): Boolean

    /** Up to [length] UTF-16 units before the cursor, or null if the app cannot tell. */
    fun textBeforeCursor(length: Int): String?
}

/**
 * One keyboard's typing: hands each key to the engine and applies what the
 * engine says to the text field. Holds the platform safety rules (SPEC 6,
 * D53): the word is forgotten whenever the cursor moves by anything other
 * than this keyboard (rule 1), a correction always reaches the field before
 * its boundary (rule 2), password fields get no Telex (rule 3), and the
 * Delete toggle checks the text before the cursor first (rule 7).
 *
 * Main thread only. Never logs or stores what is typed.
 */
class TypingSession(
    private val engine: Engine,
    private val editor: TextEditor,
    /** Milliseconds from any fixed start; a parameter so tests can move time. */
    private val clock: () -> Long = { System.nanoTime() / 1_000_000 },
    private val onLearnedChanged: (List<LearnedWord>) -> Unit = {},
) {
    private val mirror = WordMirror()

    /** True in password and number fields: every key types itself, no Telex. */
    var passive = false
        private set

    /** Whether a tap near a key's edge may type the key across it (D74). */
    private enum class SmartTouch {
        /** The word was started by this keyboard, right after a boundary. */
        ON,

        /** The word was edited with Delete: every tap types the key it hit. */
        OFF,

        /** The cursor moved and nothing was typed since: ON only at the start of the field. */
        MOVED,
    }

    private var smartTouch = SmartTouch.MOVED

    /** The next Delete comes right after Enter (D36: toggle only when sure). */
    private var deleteAfterEnter = false

    // Where this keyboard believes the selection is (UTF-16 offsets), -1 if
    // unknown, and the cursor positions its own edits will report back, each
    // with the time of the edit. Android reports within milliseconds, so a
    // position still unreported after EXPECTED_TTL_MS is dropped: a later tap
    // that lands on it is a tap, not a late report of this keyboard's edit.
    private var selStart = -1
    private var selEnd = -1
    private val expected = ArrayDeque<Int>()
    private val expectedAt = ArrayDeque<Long>()
    private var adoptNext = false

    /** A field got focus (SPEC 6 rule 1: a focus change forgets the word). */
    fun startInput(selectionStart: Int, selectionEnd: Int, passive: Boolean) {
        resetWord()
        this.passive = passive
        clearExpected()
        adoptNext = false
        setSelection(selectionStart, selectionEnd)
    }

    fun finishInput() {
        resetWord()
        clearExpected()
        adoptNext = false
    }

    /** Forget the word and sentence context. Learned words stay. */
    fun resetWord() {
        engine.reset()
        mirror.reset()
        deleteAfterEnter = false
        smartTouch = SmartTouch.MOVED
    }

    /**
     * The key a tap near a key's edge means (D74): [near] holds the letter
     * under the finger, then the letters just across the edge, nearest
     * first. Stands back unless the engine has seen the whole word: not after
     * a Delete until the word ends (so a deleted letter can always be typed
     * again exactly), and not in a word that was there before the cursor.
     */
    fun chooseKey(near: IntArray): Int {
        if (near.size < 2 || passive) return near[0]
        settleSmartTouch()
        if (smartTouch != SmartTouch.ON) return near[0]
        return near.getOrElse(engine.chooseKey(near)) { near[0] }
    }

    /**
     * The first key after the cursor moved. Elsewhere than at the start of
     * the field it may go on a word that is already there, and asking the app
     * for the text would make this key wait (D55): stand back for one word.
     */
    private fun settleSmartTouch() {
        if (smartTouch != SmartTouch.MOVED) return
        smartTouch = if (known() && minOf(selStart, selEnd) == 0) SmartTouch.ON else SmartTouch.OFF
    }

    /**
     * The field reports a new selection. Our own edits report positions we
     * expect; anything else (a tap, a drag, paste, the app changing its own
     * text, a sent message clearing the field) forgets the word.
     */
    fun onSelectionChanged(newStart: Int, newEnd: Int) {
        if (newStart == newEnd) {
            dropStaleExpected()
            val i = expected.indexOf(newEnd)
            if (i >= 0) {
                repeat(i + 1) { expected.removeFirst(); expectedAt.removeFirst() }
                return
            }
            if (adoptNext) {
                adoptNext = false
                clearExpected()
                setSelection(newStart, newEnd)
                return
            }
        }
        resetWord()
        clearExpected()
        adoptNext = false
        setSelection(newStart, newEnd)
    }

    /** A letter, digit or punctuation key, as a code point. */
    fun onCharacter(codePoint: Int) {
        val typed = String(Character.toChars(codePoint))
        deleteAfterEnter = false
        if (passive) {
            edit { commit(typed) }
            return
        }
        if (isKey(codePoint)) {
            settleSmartTouch()
            val action = engine.feedKey(codePoint)
            mirror.apply(action, codePoint)
            perform(action) { commit(typed) }
        } else {
            val action = engine.feedBoundary(codePoint)
            mirror.applyBoundary(action, codePoint)
            perform(action) { commit(typed) }
            smartTouch = SmartTouch.ON
        }
        saveLearnedIfChanged()
    }

    fun onEnter() {
        if (passive) {
            edit { enterKey() }
            return
        }
        val action = engine.feedBoundary('\n'.code)
        mirror.applyBoundary(action, '\n'.code)
        perform(action) { enterKey() }
        deleteAfterEnter = true
        smartTouch = SmartTouch.ON
        saveLearnedIfChanged()
    }

    fun onDelete() {
        val afterEnter = deleteAfterEnter
        deleteAfterEnter = false
        if (passive) {
            edit { deleteKey() }
            return
        }
        val expectedText = mirror.lastWordAndBoundary
        val selection = selectionActive()
        if (afterEnter) {
            val tail = expectedText?.let { editor.textBeforeCursor(it.length) }
            if (!ToggleGuard.allowedAfterEnter(selection, tail, expectedText)) resetWord()
        } else if (expectedText != null) {
            val tail = editor.textBeforeCursor(expectedText.length)
            if (!ToggleGuard.allowedAfterBoundary(selection, tail, expectedText)) resetWord()
        }
        val action = engine.feedDelete()
        mirror.apply(action, null)
        perform(action) { deleteKey() }
        smartTouch = SmartTouch.OFF
        saveLearnedIfChanged()
    }

    // ---- applying actions --------------------------------------------------

    /** SPEC 6 rule 2: the correction first, then the key, in one batch. */
    private inline fun perform(action: EngineAction, crossinline pass: () -> Unit) {
        edit {
            if (action.kind != EngineAction.Kind.PASS_THROUGH) {
                deleteBefore(action.backspaces)
                commit(action.text)
            }
            if (action.kind != EngineAction.Kind.REPLACE) pass()
        }
    }

    private inline fun edit(block: () -> Unit) {
        editor.beginBatch()
        try {
            block()
        } finally {
            editor.endBatch()
        }
    }

    private fun commit(text: String) {
        if (text.isEmpty()) return
        editor.commit(text)
        if (known()) moveTo(minOf(selStart, selEnd) + text.length) else adoptNext = true
    }

    private fun deleteBefore(codePoints: Int) {
        if (codePoints <= 0) return
        editor.deleteBefore(codePoints)
        // The engine only deletes what it typed: letters and punctuation,
        // one UTF-16 unit each.
        if (known() && !selectionActive()) moveTo(maxOf(0, selEnd - codePoints)) else unknown()
    }

    private fun deleteKey() {
        val selection = selectionActive()
        val removed = editor.deleteKey(selection)
        when {
            selection -> moveTo(minOf(selStart, selEnd))
            removed < 0 || !known() -> unknown()
            removed > 0 -> moveTo(selEnd - removed)
        }
    }

    private fun enterKey() {
        if (editor.enter()) {
            if (known()) moveTo(minOf(selStart, selEnd) + 1) else adoptNext = true
        } else {
            // The field ran its action (send, search). What it does to the
            // text is up to the app: take the next position it reports.
            unknown()
        }
    }

    private fun saveLearnedIfChanged() {
        engine.takeLearnedChange()?.let(onLearnedChanged)
    }

    // ---- selection bookkeeping ---------------------------------------------

    private fun known() = selStart >= 0 && selEnd >= 0

    private fun selectionActive() = known() && selStart != selEnd

    private fun setSelection(start: Int, end: Int) {
        selStart = if (start >= 0 && end >= 0) start else -1
        selEnd = if (start >= 0 && end >= 0) end else -1
    }

    private fun moveTo(pos: Int) {
        val changed = pos != selEnd || selStart != selEnd
        selStart = pos
        selEnd = pos
        if (changed) {
            expected.addLast(pos)
            expectedAt.addLast(clock())
            while (expected.size > MAX_EXPECTED) { expected.removeFirst(); expectedAt.removeFirst() }
        }
    }

    private fun clearExpected() {
        expected.clear()
        expectedAt.clear()
    }

    private fun dropStaleExpected() {
        val now = clock()
        while (expectedAt.isNotEmpty() && now - expectedAt.first() > EXPECTED_TTL_MS) {
            expected.removeFirst()
            expectedAt.removeFirst()
        }
    }

    private fun unknown() {
        selStart = -1
        selEnd = -1
        adoptNext = true
    }

    companion object {
        private const val MAX_EXPECTED = 32
        private const val EXPECTED_TTL_MS = 1000L

        /**
         * Letters and digits go to the engine as keys, everything else as a
         * boundary: the same split as the Mac shell (KeyMap.swift) and
         * `run_line` in the core.
         */
        fun isKey(codePoint: Int): Boolean {
            if (Character.isAlphabetic(codePoint)) return true
            return when (Character.getType(codePoint).toByte()) {
                Character.DECIMAL_DIGIT_NUMBER, Character.LETTER_NUMBER, Character.OTHER_NUMBER -> true
                else -> false
            }
        }
    }
}

/**
 * When the Delete key may switch the last word to its other form (SPEC 6
 * rule 7). The toggle deletes the word and its boundary and types both
 * again, so it must only run when they are still right before the cursor.
 * Same rules as `FocusGuard` in the Mac shell.
 */
object ToggleGuard {
    /**
     * Right after Enter (D36): only when sure. Enter may have sent a chat
     * message or run the field's action, so the text before the cursor must
     * be exactly the word and the new line this keyboard typed.
     */
    fun allowedAfterEnter(selectionActive: Boolean, textBefore: String?, expected: String?): Boolean {
        if (expected.isNullOrEmpty() || selectionActive || textBefore == null) return false
        return textBefore == expected
    }

    /**
     * After any other boundary, and on a repeat after Space (D40): when the
     * app answers, the text must match; no answer means toggle as before.
     * A no-break space counts as a space (D72): editable areas of web pages
     * keep a space at the end of a line that way.
     */
    fun allowedAfterBoundary(selectionActive: Boolean, textBefore: String?, expected: String?): Boolean {
        if (expected.isNullOrEmpty()) return true
        if (selectionActive) return false
        if (textBefore.isNullOrEmpty()) return true
        return plainSpaces(textBefore) == plainSpaces(expected)
    }

    private fun plainSpaces(s: String) = s.replace('\u00a0', ' ')
}
