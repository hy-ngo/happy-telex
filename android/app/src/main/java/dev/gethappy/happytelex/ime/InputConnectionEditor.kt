package dev.gethappy.happytelex.ime

import android.text.InputType
import android.view.KeyEvent
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import dev.gethappy.happytelex.typing.TextEditor

/**
 * The text field through Android's InputConnection. [connection] and [info]
 * are read on every call: they change with each field.
 */
class InputConnectionEditor(
    private val connection: () -> InputConnection?,
    private val info: () -> EditorInfo?,
) : TextEditor {
    override fun beginBatch() {
        connection()?.beginBatchEdit()
    }

    override fun endBatch() {
        connection()?.endBatchEdit()
    }

    override fun commit(text: String) {
        connection()?.commitText(text, 1)
    }

    override fun deleteBefore(codePoints: Int) {
        val ic = connection() ?: return
        if (rawKeysOnly()) {
            repeat(codePoints) { sendKey(ic, KeyEvent.KEYCODE_DEL) }
        } else {
            ic.deleteSurroundingTextInCodePoints(codePoints, 0)
        }
    }

    override fun deleteKey(selectionActive: Boolean): Int {
        val ic = connection() ?: return -1
        if (rawKeysOnly()) {
            sendKey(ic, KeyEvent.KEYCODE_DEL)
            return -1
        }
        if (selectionActive) {
            ic.commitText("", 1)
            return 0
        }
        val before = ic.getTextBeforeCursor(2, 0)
        if (before == null) {
            sendKey(ic, KeyEvent.KEYCODE_DEL)
            return -1
        }
        if (before.isEmpty()) {
            // Nothing before the cursor: some apps act on the key itself
            // (remove a chip, go back a field), so send it.
            sendKey(ic, KeyEvent.KEYCODE_DEL)
            return 0
        }
        val width = if (before.length == 2 && Character.isSurrogatePair(before[0], before[1])) 2 else 1
        ic.deleteSurroundingTextInCodePoints(1, 0)
        return width
    }

    override fun enter(): Boolean {
        val ic = connection() ?: return false
        if (rawKeysOnly()) {
            sendKey(ic, KeyEvent.KEYCODE_ENTER)
            return false
        }
        val action = editorAction(info())
        if (action != null) {
            ic.performEditorAction(action)
            return false
        }
        ic.commitText("\n", 1)
        return true
    }

    override fun textBeforeCursor(length: Int): String? =
        connection()?.getTextBeforeCursor(length, 0)?.toString()

    /** A field with no text model (TYPE_NULL, terminal-like views) takes key events for Delete and Enter. */
    private fun rawKeysOnly(): Boolean = (info()?.inputType ?: InputType.TYPE_CLASS_TEXT) == InputType.TYPE_NULL

    private fun sendKey(ic: InputConnection, code: Int) {
        ic.sendKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, code))
        ic.sendKeyEvent(KeyEvent(KeyEvent.ACTION_UP, code))
    }

    companion object {
        /** The field's own Enter action (send, search, go, next, done), or null for a new line. */
        fun editorAction(info: EditorInfo?): Int? {
            if (info == null) return null
            if (info.imeOptions and EditorInfo.IME_FLAG_NO_ENTER_ACTION != 0) return null
            val action = info.imeOptions and EditorInfo.IME_MASK_ACTION
            return when (action) {
                EditorInfo.IME_ACTION_NONE, EditorInfo.IME_ACTION_UNSPECIFIED -> null
                else -> action
            }
        }
    }
}
