package dev.gethappy.happytelex

import android.content.Context
import android.content.SharedPreferences

/**
 * The keyboard's two switches: key sound and key vibration (D58). Both on
 * by default. Stored on this phone only; they say nothing about what is
 * typed.
 */
class KeyboardSettings(context: Context) {
    private val prefs: SharedPreferences =
        context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    var sound: Boolean
        get() = prefs.getBoolean(KEY_SOUND, true)
        set(value) = prefs.edit().putBoolean(KEY_SOUND, value).apply()

    var vibration: Boolean
        get() = prefs.getBoolean(KEY_VIBRATION, true)
        set(value) = prefs.edit().putBoolean(KEY_VIBRATION, value).apply()

    companion object {
        private const val FILE = "keyboard_settings"
        private const val KEY_SOUND = "sound"
        private const val KEY_VIBRATION = "vibration"
    }
}
