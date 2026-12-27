package dev.gethappy.happytelex

import android.view.inputmethod.EditorInfo
import android.widget.EditText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.gethappy.happytelex.core.LearnedWord
import dev.gethappy.happytelex.core.NativeEngine
import dev.gethappy.happytelex.ime.InputConnectionEditor
import dev.gethappy.happytelex.typing.TypingSession
import dev.gethappy.happytelex.typing.preferredForm
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The real engine (Rust core through JNI) and the keyboard's typing logic,
 * writing into a real Android text field through its InputConnection.
 * Runs the engine's own case files (core/tests/cases.tsv, gate 4, and
 * corpus.tsv, gate 5): the phone must give the same text as `cargo test`.
 */
@RunWith(AndroidJUnit4::class)
class EngineCasesTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()

    @Test
    fun telexBasics() {
        assertEquals("tôi có meeting", type("tooi cos meeting"))
        assertEquals("Việt Nam", type("Vieetj Nam"))
        assertEquals("được", type("dduowcj"))
        assertEquals("đi lát", type("ddi last"))
    }

    @Test
    fun deleteToggleSwitchesTheLastWord() {
        // `last` at the start of a sentence stays English; Delete right
        // after the space switches it (SPEC 4, Delete toggle).
        assertEquals("lát ", type("last \b"))
    }

    /** D82: the word is right on screen before any space. */
    @Test
    fun wordsShowWhileTyping() {
        assertEquals("chuyển", type("chuyeern", enter = false))
        assertEquals("coord", type("coord", enter = false))
        assertEquals("what", type("what", enter = false))
        assertEquals("is", type("is", enter = false))
        assertEquals("đổ", type("ddooir\b", enter = false))
        assertEquals("ư ", type("w \b"))
    }

    /** D84: a space fixes one wrong key; Delete brings the keys back. */
    @Test
    fun spaceFixesOneWrongKey() {
        assertEquals("request ", type("reqyest ", enter = false))
        assertEquals("không ", type("khpong ", enter = false))
        assertEquals("reqyest ", type("reqyest \b", enter = false))
        assertEquals("james ", type("james ", enter = false))
    }

    /** D86: the settings screen shows a learned word as it will be typed. */
    @Test
    fun learnedWordsShowTheirPreferredForm() {
        val scratch = NativeEngine.create()!!
        for ((word, form) in listOf("last" to "lát", "been" to "bên", "car" to "cả")) {
            assertEquals(form, preferredForm(LearnedWord(word, LearnedWord.Reading.VIETNAMESE), scratch))
            assertEquals(word, preferredForm(LearnedWord(word, LearnedWord.Reading.ENGLISH), scratch))
        }
        scratch.close()
    }

    @Test
    fun gate4RuleTaggedCases() = runCaseFile("cases.tsv", hasRule = true)

    @Test
    fun gate5MixedCorpus() = runCaseFile("corpus.tsv", hasRule = false)

    private fun runCaseFile(name: String, hasRule: Boolean) {
        val text = instrumentation.context.assets.open(name).bufferedReader(Charsets.UTF_8).readText()
        val failures = ArrayList<String>()
        var checked = 0
        for ((n, line) in text.lines().withIndex()) {
            if (line.isBlank() || line.startsWith("#")) continue
            val cells = line.split('\t')
            val skip = if (hasRule) 1 else 0
            if (cells.size < skip + 2) continue
            val keys = unescape(cells[skip])
            val want = unescape(cells[skip + 1])
            val known = cells.getOrNull(skip + 2)?.trim() == "known"
            if (known) continue // a SPEC section 5 limit: checked by cargo test
            val got = type(keys)
            checked++
            if (got != want) failures.add("line ${n + 1}: keys ${show(keys)} gave ${show(got)}, want ${show(want)}")
        }
        assertTrue("no cases read from $name", checked > 0)
        assertTrue("$name: ${failures.size} of $checked differ\n" + failures.joinToString("\n"), failures.isEmpty())
    }

    /**
     * Types [keys] into a fresh multi-line text field with a fresh engine,
     * like `run_line` in core/src/lib.rs: U+0008 is the Delete key, and the
     * end of the line is Enter (removed again from the result).
     */
    private fun type(keys: String, enter: Boolean = true): String {
        var result = ""
        instrumentation.runOnMainSync {
            val field = EditText(instrumentation.targetContext)
            field.setSingleLine(false)
            field.setText("")
            field.setSelection(0)
            val info = EditorInfo()
            val ic = field.onCreateInputConnection(info)
            assertNotNull(ic)
            info.imeOptions = info.imeOptions or EditorInfo.IME_FLAG_NO_ENTER_ACTION
            val engine = NativeEngine.create()
            assertNotNull("native engine did not load", engine)
            engine!!.use {
                val session = TypingSession(it, InputConnectionEditor({ ic }, { info }))
                session.startInput(0, 0, passive = false)
                keys.codePoints().forEach { c ->
                    when (c) {
                        0x8 -> session.onDelete()
                        '\n'.code -> session.onEnter()
                        else -> session.onCharacter(c)
                    }
                }
                if (enter) session.onEnter()
            }
            result = field.text.toString().removeSuffix("\n")
        }
        return result
    }

    private fun unescape(cell: String): String {
        val out = StringBuilder()
        var i = 0
        while (i < cell.length) {
            val c = cell[i++]
            if (c != '\\' || i >= cell.length) {
                out.append(c)
                continue
            }
            when (val e = cell[i++]) {
                'b' -> out.append('\u0008')
                's' -> out.append(' ')
                'n' -> out.append('\n')
                't' -> out.append('\t')
                '\\' -> out.append('\\')
                else -> out.append('\\').append(e)
            }
        }
        return out.toString()
    }

    private fun show(s: String) = "\"" + s.replace("\u0008", "\\b").replace("\n", "\\n") + "\""
}
