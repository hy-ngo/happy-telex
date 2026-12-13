package dev.gethappy.happytelex.typing

import dev.gethappy.happytelex.core.Engine
import dev.gethappy.happytelex.core.EngineAction
import dev.gethappy.happytelex.core.EngineAction.Kind
import dev.gethappy.happytelex.core.LearnedCodec
import dev.gethappy.happytelex.core.LearnedWord
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/**
 * The keyboard's typing logic on the JVM, with a scripted engine and a text
 * field kept in memory. The real engine runs in EngineCasesTest on a device.
 */
class TypingSessionTest {
    private lateinit var engine: FakeEngine
    private lateinit var editor: FakeEditor
    private lateinit var saved: MutableList<List<LearnedWord>>
    private lateinit var session: TypingSession
    private var now = 0L

    @Before
    fun setUp() {
        engine = FakeEngine()
        editor = FakeEditor()
        saved = ArrayList()
        now = 0L
        session = TypingSession(engine, editor, clock = { now }) { saved.add(it) }
        session.startInput(0, 0, passive = false)
        engine.resets = 0
    }

    private fun type(s: String) = s.codePoints().forEach { session.onCharacter(it) }

    /** A tap on j near the edge of u: which one is typed. */
    private fun nearTap() = session.chooseKey(intArrayOf('j'.code, 'u'.code)).toChar()

    @Test
    fun aTapNearAnEdgeAsksTheEngine() {
        assertEquals('u', nearTap()) // the start of an empty field
        type("nh")
        assertEquals('u', nearTap())
        assertEquals('j', session.chooseKey(intArrayOf('j'.code)).toChar())
    }

    @Test
    fun afterDeleteEveryTapTypesTheKeyItHitUntilTheWordEnds() {
        type("nhu")
        session.onDelete()
        assertEquals('j', nearTap())
        type("j")
        assertEquals('j', nearTap())
        type(" ")
        assertEquals('u', nearTap())
    }

    @Test
    fun inAWordThatWasAlreadyThereTapsAreLeftAlone() {
        type("abc")
        now += 5_000 // no late report of this keyboard's own edits
        session.onSelectionChanged(2, 2) // a tap inside the word
        assertEquals('j', nearTap())
        type("d")
        assertEquals('j', nearTap())
        type(" ")
        assertEquals('u', nearTap())
    }

    @Test
    fun inAFieldWhoseCursorIsUnknownTapsAreLeftAloneUntilABoundary() {
        session.startInput(-1, -1, passive = false)
        assertEquals('j', nearTap())
        session.onEnter()
        assertEquals('u', nearTap())
    }

    @Test
    fun passwordFieldsGetNoSmartTouch() {
        session.startInput(0, 0, passive = true)
        assertEquals('j', nearTap())
    }

    @Test
    fun keysTheEngineLeavesAloneAreTyped() {
        type("ab")
        assertEquals("ab", editor.text.toString())
        assertEquals(listOf("key a", "key b"), engine.calls)
    }

    @Test
    fun lettersGoToFeedKeyAndPunctuationToFeedBoundary() {
        type("a1 ,")
        assertEquals(listOf("key a", "key 1", "boundary  ", "boundary ,"), engine.calls)
    }

    @Test
    fun correctionReplacesTextThenTheBoundaryIsTyped() {
        type("me")
        engine.next.add(EngineAction(Kind.REPLACE, 1, "ê"))
        type("e") // the second e makes ê and is not typed itself
        assertEquals("mê", editor.text.toString())
        engine.next.add(EngineAction(Kind.REPLACE_THEN_PASS, 2, "mee"))
        type(" ")
        assertEquals("mee ", editor.text.toString())
        assertEquals(0, editor.batchDepth)
    }

    @Test
    fun ownEditsReportedLateDoNotForgetTheWord() {
        type("abc")
        engine.next.add(EngineAction(Kind.REPLACE, 1, "ĉ"))
        type("d")
        // The field reports each position after the fact, in order.
        session.onSelectionChanged(1, 1)
        session.onSelectionChanged(2, 2)
        session.onSelectionChanged(3, 3)
        session.onSelectionChanged(2, 2) // inside the correction batch
        session.onSelectionChanged(3, 3)
        assertEquals(0, engine.resets)
    }

    @Test
    fun aTapElsewhereForgetsTheWord() {
        type("abc")
        session.onSelectionChanged(1, 1)
        session.onSelectionChanged(2, 2)
        session.onSelectionChanged(3, 3)
        assertEquals(0, engine.resets)
        session.onSelectionChanged(1, 1)
        assertEquals(1, engine.resets)
        // Typing goes on from the new place without a reset.
        editor.selStart = 1
        editor.selEnd = 1
        type("x")
        session.onSelectionChanged(2, 2)
        assertEquals(1, engine.resets)
    }

    @Test
    fun aTapOnAnUnreportedOldPositionStillForgetsTheWord() {
        // The field never reported the edits; later the user taps where the
        // first letter ended. That is a tap, not a late report.
        type("abc")
        now += 5_000
        session.onSelectionChanged(1, 1)
        assertEquals(1, engine.resets)
    }

    @Test
    fun aSelectionForgetsTheWord() {
        type("abc")
        session.onSelectionChanged(0, 3)
        assertEquals(1, engine.resets)
    }

    @Test
    fun unknownStartPositionIsTakenFromTheFirstReport() {
        session.startInput(-1, -1, passive = false)
        engine.resets = 0
        type("a")
        session.onSelectionChanged(1, 1)
        type("b")
        session.onSelectionChanged(2, 2)
        assertEquals(0, engine.resets)
    }

    @Test
    fun toggleAfterSpaceRunsWhenTheTextMatches() {
        type("last ")
        engine.next.add(EngineAction(Kind.REPLACE, 5, "lát "))
        session.onDelete()
        assertEquals("lát ", editor.text.toString())
        assertEquals(0, engine.resets)
    }

    @Test
    fun toggleAfterSpaceIsANormalDeleteWhenTheAppChangedTheWord() {
        type("last ")
        // Something else rewrote the word in the field.
        editor.text.replace(0, 5, "lest ")
        session.onDelete()
        assertEquals(1, engine.resets)
        assertEquals("lest", editor.text.toString())
    }

    @Test
    fun toggleAfterSpaceRunsWhenTheAppGivesNoAnswer() {
        type("last ")
        editor.answers = false
        engine.next.add(EngineAction(Kind.REPLACE, 5, "lát "))
        session.onDelete()
        assertEquals(0, engine.resets)
        assertEquals("lát ", editor.text.toString())
    }

    @Test
    fun toggleAfterEnterNeedsTheTextToMatch() {
        type("last")
        session.onEnter()
        assertEquals("last\n", editor.text.toString())
        engine.next.add(EngineAction(Kind.REPLACE, 5, "lát\n"))
        session.onDelete()
        assertEquals(0, engine.resets)
        assertEquals("lát\n", editor.text.toString())
    }

    @Test
    fun toggleAfterEnterIsANormalDeleteWhenTheAppGivesNoAnswer() {
        type("last")
        session.onEnter()
        editor.answers = false
        session.onDelete()
        assertEquals(1, engine.resets)
    }

    @Test
    fun enterThatSendsTakesTheNextPositionAndNeverToggles() {
        editor.enterInsertsNewline = false // a chat app's Send
        type("last")
        session.onEnter()
        assertEquals("", editor.text.toString())
        session.onSelectionChanged(0, 0)
        assertEquals(0, engine.resets)
        session.onDelete()
        assertEquals(1, engine.resets) // the field no longer holds "last\n"
    }

    @Test
    fun passwordFieldsNeverReachTheEngine() {
        session.startInput(0, 0, passive = true)
        engine.calls.clear()
        type("aa ")
        session.onDelete()
        session.onEnter()
        assertTrue(engine.calls.isEmpty())
        assertEquals("aa\n", editor.text.toString())
    }

    @Test
    fun deleteKeyRemovesASelection() {
        type("abc")
        editor.selStart = 0
        editor.selEnd = 3
        session.onSelectionChanged(0, 3)
        session.onDelete()
        assertEquals("", editor.text.toString())
    }

    @Test
    fun learnedChangesAreSaved() {
        val list = listOf(LearnedWord("last", LearnedWord.Reading.VIETNAMESE))
        engine.learnedChange = list
        type("a")
        assertEquals(listOf(list), saved)
        type("b")
        assertEquals(1, saved.size)
    }

    // ---- WordMirror and codec ----------------------------------------------

    @Test
    fun mirrorKeepsTheLastWordAndBoundary() {
        val m = WordMirror()
        "last".forEach { m.apply(EngineAction.PASS, it.code) }
        m.applyBoundary(EngineAction.PASS, ' '.code)
        assertEquals("last ", m.lastWordAndBoundary)
        m.apply(EngineAction(Kind.REPLACE, 5, "lát "), null)
        assertEquals("lát ", m.lastWordAndBoundary)
        m.apply(EngineAction.PASS, null) // a plain Delete after the toggle
        assertNull(m.lastWordAndBoundary)
    }

    @Test
    fun learnedCodecRoundTripsAndSkipsJunk() {
        val words = listOf(
            LearnedWord("last", LearnedWord.Reading.VIETNAMESE),
            LearnedWord("max", LearnedWord.Reading.ENGLISH),
        )
        assertEquals(words, LearnedCodec.decode(LearnedCodec.encode(words)))
        assertEquals(emptyList<LearnedWord>(), LearnedCodec.decode("Last\tV\nmax\tX\n\tE\nab\n"))
    }

    @Test
    fun toggleGuardRules() {
        assertFalse(ToggleGuard.allowedAfterEnter(false, null, "a\n"))
        assertFalse(ToggleGuard.allowedAfterEnter(true, "a\n", "a\n"))
        assertTrue(ToggleGuard.allowedAfterEnter(false, "a\n", "a\n"))
        assertTrue(ToggleGuard.allowedAfterBoundary(false, null, "a "))
        assertTrue(ToggleGuard.allowedAfterBoundary(false, "", "a "))
        assertFalse(ToggleGuard.allowedAfterBoundary(false, "b ", "a "))
        assertFalse(ToggleGuard.allowedAfterBoundary(true, "a ", "a "))
        // Editable areas of web pages keep the last space as U+00A0 (D72).
        assertTrue(ToggleGuard.allowedAfterBoundary(false, "bus\u00a0", "bus "))
        assertFalse(ToggleGuard.allowedAfterBoundary(false, "bú\u00a0", "bus "))
        assertFalse(ToggleGuard.allowedAfterBoundary(false, "us\u00a0\u00a0", "bus "))
        assertFalse(ToggleGuard.allowedAfterBoundary(false, "bus\u2003", "bus "))
    }
}

/** Returns the queued actions in order, then pass-through. */
private class FakeEngine : Engine {
    val next = ArrayDeque<EngineAction>()
    val calls = ArrayList<String>()
    var resets = 0
    var learnedChange: List<LearnedWord>? = null

    private fun take() = next.removeFirstOrNull() ?: EngineAction.PASS

    override fun feedKey(codePoint: Int): EngineAction {
        calls.add("key " + String(Character.toChars(codePoint)))
        return take()
    }

    override fun feedBoundary(codePoint: Int): EngineAction {
        calls.add("boundary " + String(Character.toChars(codePoint)))
        return take()
    }

    override fun feedDelete(): EngineAction {
        calls.add("delete")
        return take()
    }

    /** What [chooseKey] answers: the second key, as if the first did not fit. */
    override fun chooseKey(codePoints: IntArray): Int = 1

    override fun reset() {
        resets++
    }

    override fun loadLearned(words: List<LearnedWord>) = words.size

    override fun takeLearnedChange(): List<LearnedWord>? = learnedChange.also { learnedChange = null }
}

/** A text field in memory. */
private class FakeEditor : TextEditor {
    val text = StringBuilder()
    var selStart = 0
    var selEnd = 0
    var answers = true
    var enterInsertsNewline = true
    var batchDepth = 0

    override fun beginBatch() {
        batchDepth++
    }

    override fun endBatch() {
        batchDepth--
    }

    override fun commit(text: String) {
        val a = minOf(selStart, selEnd)
        val b = maxOf(selStart, selEnd)
        this.text.replace(a, b, text)
        selStart = a + text.length
        selEnd = selStart
    }

    override fun deleteBefore(codePoints: Int) {
        var i = selStart
        repeat(codePoints) { if (i > 0) i = text.offsetByCodePoints(i, -1) }
        text.delete(i, selStart)
        selStart = i
        selEnd = i
    }

    override fun deleteKey(selectionActive: Boolean): Int {
        if (selStart != selEnd) {
            commit("")
            return 0
        }
        if (selStart == 0) return 0
        val i = text.offsetByCodePoints(selStart, -1)
        val width = selStart - i
        text.delete(i, selStart)
        selStart = i
        selEnd = i
        return width
    }

    override fun enter(): Boolean {
        if (enterInsertsNewline) {
            commit("\n")
            return true
        }
        text.setLength(0)
        selStart = 0
        selEnd = 0
        return false
    }

    override fun textBeforeCursor(length: Int): String? =
        if (!answers) null else text.substring(maxOf(0, selStart - length), selStart)
}
