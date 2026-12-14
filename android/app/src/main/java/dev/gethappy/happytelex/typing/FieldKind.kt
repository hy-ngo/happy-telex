package dev.gethappy.happytelex.typing

import android.text.InputType
import android.view.inputmethod.EditorInfo

/** What the app says about a text field, as the keyboard reads it. */
object FieldKind {
    /** The app did not say what kind of field it is. */
    private const val NO_CLASS = 0

    /**
     * SPEC 6 rule 3: no Telex in password fields. Number, phone and date
     * fields get none either: they hold no words.
     *
     * Some apps (Shopee) call their search box a "visible password", a known
     * trick to turn off a keyboard's suggestions. A field whose Enter key
     * searches is not a password, so it gets Telex (D75). A hidden password
     * never does, whatever its Enter key.
     *
     * React Native sends such a type without saying the field is text at
     * all (class 0), and does the same for web addresses. Those are text
     * fields too (D76).
     */
    fun isPassive(inputType: Int, imeOptions: Int): Boolean {
        val cls = inputType and InputType.TYPE_MASK_CLASS
        if (cls != InputType.TYPE_CLASS_TEXT && cls != NO_CLASS) return true
        return when (inputType and InputType.TYPE_MASK_VARIATION) {
            InputType.TYPE_TEXT_VARIATION_PASSWORD, InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD -> true
            InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD ->
                imeOptions and EditorInfo.IME_MASK_ACTION != EditorInfo.IME_ACTION_SEARCH
            else -> false
        }
    }
}
