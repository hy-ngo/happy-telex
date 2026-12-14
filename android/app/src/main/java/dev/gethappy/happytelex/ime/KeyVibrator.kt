package dev.gethappy.happytelex.ime

import android.content.Context
import android.os.Build
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.Vibrator

/**
 * The short vibration of a key. It asks the phone's vibrator directly: the
 * usual way (View.performHapticFeedback) does nothing on a phone whose own
 * "vibrate on touch" setting is off, even with this keyboard's switch on
 * (D77). A phone with all vibration turned off still stays still. Before
 * Android 13 an app cannot name this purpose, and the phone's setting may
 * still win.
 */
class KeyVibrator(context: Context) {
    @Suppress("DEPRECATION")
    private val vibrator = context.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator

    private val effect: VibrationEffect? by lazy {
        val v = vibrator
        when {
            v == null || !v.hasVibrator() -> null
            // The phone maker's own click, where there is one.
            Build.VERSION.SDK_INT >= 30 &&
                v.areAllEffectsSupported(VibrationEffect.EFFECT_CLICK) == Vibrator.VIBRATION_EFFECT_SUPPORT_YES ->
                VibrationEffect.createPredefined(VibrationEffect.EFFECT_CLICK)
            else -> VibrationEffect.createOneShot(TAP_MS, VibrationEffect.DEFAULT_AMPLITUDE)
        }
    }

    fun tap() {
        val e = effect ?: return
        if (Build.VERSION.SDK_INT >= 33) {
            // Without a purpose Android files a vibration this short under
            // "touch" and the phone's setting blocks it again.
            vibrator?.vibrate(e, VibrationAttributes.createForUsage(VibrationAttributes.USAGE_PHYSICAL_EMULATION))
        } else {
            vibrator?.vibrate(e)
        }
    }

    private companion object {
        const val TAP_MS = 20L
    }
}
