package dev.gethappy.happytelex.switcher

import android.app.Activity
import android.os.Bundle
import android.view.inputmethod.InputMethodManager

/**
 * An invisible screen that only opens Android's keyboard list. Android shows
 * that list only for the app in front, so the Quick Settings tile opens this
 * screen first. It closes when the list closes.
 */
class KeyboardPickerActivity : Activity() {
    private var pickerShown = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        pickerShown = savedInstanceState?.getBoolean(KEY_SHOWN) ?: false
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus) return
        if (pickerShown) {
            // Focus came back: the list was closed or a keyboard was picked.
            finish()
            return
        }
        val imm = getSystemService(InputMethodManager::class.java)
        if (imm == null) {
            finish()
            return
        }
        imm.showInputMethodPicker()
        pickerShown = true
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putBoolean(KEY_SHOWN, pickerShown)
    }

    private companion object {
        const val KEY_SHOWN = "picker_shown"
    }
}
