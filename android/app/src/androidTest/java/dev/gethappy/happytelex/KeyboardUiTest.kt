package dev.gethappy.happytelex

import android.content.Intent
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.uiautomator.By
import androidx.test.uiautomator.UiDevice
import androidx.test.uiautomator.UiObject2
import androidx.test.uiautomator.Until
import dev.gethappy.happytelex.switcher.KeyboardPickerActivity
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/**
 * End to end on an emulator: turn the happyTelex keyboard on, open the
 * app's try-it field, tap the on-screen keys and read the field.
 */
@RunWith(AndroidJUnit4::class)
class KeyboardUiTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private val device = UiDevice.getInstance(instrumentation)
    private val imeId = "${context.packageName}/.ime.HappyTelexIme"

    @Before
    fun turnKeyboardOn() {
        device.executeShellCommand("ime enable $imeId")
        device.executeShellCommand("ime set $imeId")
    }

    @After
    fun restoreKeyboard() {
        device.executeShellCommand("ime reset")
    }

    @Test
    fun tappingKeysTypesVietnameseAndEnglish() {
        openTryField()
        tap("tooi cos meeting ")
        assertEquals("tôi có meeting ", field().text)
    }

    @Test
    fun deleteRightAfterTheSpaceSwitchesTheWord() {
        openTryField()
        tap("last ")
        assertEquals("last ", field().text)
        key(context.getString(R.string.key_delete)).click()
        device.waitForIdle()
        assertEquals("lát ", field().text)
    }

    @Test
    fun shiftCapitalizesOneLetterAndDoubleTapLocksCapitals() {
        openTryField()
        screenshot("shift-off")
        key(context.getString(R.string.key_shift)).click()
        assertNotNull("Shift does not show as on", key(context.getString(R.string.key_shift_on)))
        screenshot("shift-on")
        tap("hi ")
        assertEquals("Hi ", field().text)

        // Two quick taps lock capitals.
        val shift = key(context.getString(R.string.key_shift)).visibleCenter
        device.click(shift.x, shift.y)
        device.click(shift.x, shift.y)
        assertNotNull("Shift does not show as locked", key(context.getString(R.string.key_shift_locked)))
        screenshot("shift-locked")
        tap("ok")
        assertEquals("Hi OK", field().text)
    }

    @Test
    fun theNumberRowTypesDigitsAndTheGlobeKeyIsThere() {
        openTryField()
        tap("a1 2")
        assertEquals("a1 2", field().text)
        assertNotNull("no globe key", key(context.getString(R.string.key_next_keyboard)))
    }

    @Test
    fun theQuickSettingsTileScreenOpensTheKeyboardList() {
        device.pressHome()
        context.startActivity(
            Intent(context, KeyboardPickerActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
        // The system's list shows the names of the keyboards that are on,
        // ours among them. The launcher may show the app's name too: skip it.
        val shown = waitFor { listShown() }
        assertTrue("the keyboard list did not open: ${windowSummary()}", shown)
        screenshot("keyboard-list")
        device.pressBack()
        assertTrue("the keyboard list stayed open", waitFor { !listShown() })
    }

    private fun listShown(): Boolean =
        device.findObjects(By.textStartsWith(ourName())).any {
            val pkg = it.applicationPackage ?: ""
            pkg != context.packageName && !pkg.contains("launcher")
        }

    private fun waitFor(condition: () -> Boolean): Boolean {
        val end = System.currentTimeMillis() + TIMEOUT_MS
        while (System.currentTimeMillis() < end) {
            if (condition()) return true
            Thread.sleep(200)
        }
        return false
    }

    private fun ourName() = context.getString(R.string.ime_name)

    /** What is on screen, for the failure message. */
    private fun windowSummary(): String =
        device.findObjects(By.textContains("")).take(20).joinToString { "${it.applicationPackage}:${it.text}" }
    }

    /** Saved on the emulator for the CI run to keep, so the keys can be seen. */
    private fun screenshot(name: String) {
        device.waitForIdle()
        device.executeShellCommand("screencap -p /sdcard/Download/happytelex-$name.png")
    }

    private fun openTryField(): UiObject2 {
        context.startActivity(
            Intent(context, SettingsActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK),
        )
        val field = device.wait(Until.findObject(By.res(context.packageName, "try_field")), TIMEOUT_MS)
        assertNotNull("the try-it field did not appear", field)
        field.click()
        assertNotNull("the happyTelex keyboard did not appear", device.wait(Until.findObject(By.desc("q")), TIMEOUT_MS))
        return field
    }

    private fun field(): UiObject2 = device.findObject(By.res(context.packageName, "try_field"))

    private fun key(description: String): UiObject2 {
        val k = device.wait(Until.findObject(By.desc(description)), TIMEOUT_MS)
        assertNotNull("no key \"$description\"", k)
        return k
    }

    private fun tap(text: String) {
        for (c in text) {
            key(if (c == ' ') context.getString(R.string.key_space) else c.toString()).click()
            device.waitForIdle()
        }
    }

    companion object {
        private const val TIMEOUT_MS = 10_000L
    }
}
