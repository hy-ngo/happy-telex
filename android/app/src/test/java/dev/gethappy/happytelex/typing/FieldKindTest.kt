package dev.gethappy.happytelex.typing

import android.text.InputType.TYPE_CLASS_NUMBER
import android.text.InputType.TYPE_CLASS_PHONE
import android.text.InputType.TYPE_CLASS_TEXT
import android.text.InputType.TYPE_NULL
import android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
import android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
import android.text.InputType.TYPE_TEXT_VARIATION_URI
import android.text.InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
import android.text.InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD
import android.view.inputmethod.EditorInfo.IME_ACTION_DONE
import android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH
import android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FieldKindTest {
    private fun text(variation: Int) = TYPE_CLASS_TEXT or variation

    @Test
    fun aSearchBoxThatCallsItselfAVisiblePasswordGetsTelex() {
        val type = text(TYPE_TEXT_VARIATION_VISIBLE_PASSWORD) or TYPE_TEXT_FLAG_NO_SUGGESTIONS
        assertFalse(FieldKind.isPassive(type, IME_ACTION_SEARCH))
        assertFalse(FieldKind.isPassive(type, IME_ACTION_SEARCH or IME_FLAG_NO_EXTRACT_UI))
    }

    @Test
    fun passwordsGetNoTelex() {
        assertTrue(FieldKind.isPassive(text(TYPE_TEXT_VARIATION_VISIBLE_PASSWORD), IME_ACTION_DONE))
        assertTrue(FieldKind.isPassive(text(TYPE_TEXT_VARIATION_VISIBLE_PASSWORD), 0))
        assertTrue(FieldKind.isPassive(text(TYPE_TEXT_VARIATION_PASSWORD), IME_ACTION_SEARCH))
        assertTrue(FieldKind.isPassive(text(TYPE_TEXT_VARIATION_WEB_PASSWORD), IME_ACTION_SEARCH))
    }

    @Test
    fun reactNativeFieldsThatDoNotSayTheyAreTextFollowTheSameRules() {
        // Its keyboardType "visible-password" and "url" leave the class out.
        assertFalse(FieldKind.isPassive(TYPE_TEXT_VARIATION_VISIBLE_PASSWORD, IME_ACTION_SEARCH))
        assertFalse(FieldKind.isPassive(TYPE_TEXT_VARIATION_URI, IME_ACTION_DONE))
        assertTrue(FieldKind.isPassive(TYPE_TEXT_VARIATION_VISIBLE_PASSWORD, IME_ACTION_DONE))
        assertTrue(FieldKind.isPassive(TYPE_TEXT_VARIATION_PASSWORD, IME_ACTION_SEARCH))
    }

    @Test
    fun textGetsTelexAndNumbersDoNot() {
        assertFalse(FieldKind.isPassive(TYPE_CLASS_TEXT, 0))
        assertFalse(FieldKind.isPassive(TYPE_NULL, 0))
        assertTrue(FieldKind.isPassive(TYPE_CLASS_NUMBER, IME_ACTION_SEARCH))
        assertTrue(FieldKind.isPassive(TYPE_CLASS_PHONE, 0))
    }
}
