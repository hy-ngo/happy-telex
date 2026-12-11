package dev.gethappy.happytelex.switcher

import android.app.Activity
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.inputmethod.InputMethodManager

/**
 * An invisible screen that only opens Android's keyboard list. Android shows
 * that list only for the app whose window has focus, so the Quick Settings
 * tile opens this screen first. It closes when the list closes, and also if
 * the list never appears, so it can never sit on top of the screen unseen.
 */
class KeyboardPickerActivity : Activity() {
    private val handler = Handler(Looper.getMainLooper())
    private var asked = false

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus) return
        if (asked) {
            // Focus came back: the list was closed or a keyboard was picked.
            finish()
            return
        }
        asked = true
        // Android learns about the new focus a moment after this call, and
        // ignores the request before it does: ask after a short wait, once
        // more if the list has not appeared, then give up.
        handler.postDelayed({ showPicker() }, FIRST_TRY_MS)
        handler.postDelayed({ if (hasWindowFocus()) showPicker() }, SECOND_TRY_MS)
        handler.postDelayed({ if (hasWindowFocus()) finish() }, GIVE_UP_MS)
    }

    private fun showPicker() {
        getSystemService(InputMethodManager::class.java)?.showInputMethodPicker() ?: finish()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        super.onDestroy()
    }

    private companion object {
        const val FIRST_TRY_MS = 150L
        const val SECOND_TRY_MS = 800L
        const val GIVE_UP_MS = 2_000L
    }
}
