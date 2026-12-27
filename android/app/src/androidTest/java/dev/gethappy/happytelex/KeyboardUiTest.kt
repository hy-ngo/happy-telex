package dev.gethappy.happytelex

import android.content.Intent
import android.os.Build
import android.os.SystemClock
import android.os.Vibrator
import android.text.InputType
import android.view.InputDevice
import android.view.MotionEvent
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import androidx.test.uiautomator.By
import androidx.test.uiautomator.BySelector
import androidx.test.uiautomator.Direction
import androidx.test.uiautomator.UiDevice
import androidx.test.uiautomator.UiObject2
import androidx.test.uiautomator.Until
import dev.gethappy.happytelex.core.LearnedWord
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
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

    /**
     * Editable areas of web pages (chat, mail) keep a space at the end of
     * the line as a no-break space; the toggle must still see its word (D72).
     */
    @Test
    fun deleteRightAfterTheSpaceSwitchesTheWordInAnEditableWebArea() {
        openTryField()
        lateinit var web: WebView
        val loaded = CountDownLatch(1)
        instrumentation.runOnMainSync {
            val activity = ActivityLifecycleMonitorRegistry.getInstance()
                .getActivitiesInStage(Stage.RESUMED).first()
            web = WebView(activity)
            web.settings.javaScriptEnabled = true
            web.webViewClient = object : WebViewClient() {
                override fun onPageFinished(view: WebView?, url: String?) = loaded.countDown()
            }
            activity.setContentView(web)
            web.loadDataWithBaseURL(
                null,
                "<body style='margin:0'><div id=e contenteditable style='height:100vh;font-size:40px'></div>",
                "text/html", "utf-8", null,
            )
        }
        assertTrue("the page did not load", loaded.await(20, TimeUnit.SECONDS))
        device.waitForIdle()
        // Near the top: the keyboard covers the bottom.
        device.click(device.displayWidth / 2, device.displayHeight / 4)
        waitForWebText(web, "") { js(web, "document.activeElement.id") == "e" }
        key("q")
        tap("last ")
        waitForWebText(web, "last\u00a0")
        key(context.getString(R.string.key_delete)).click()
        waitForWebText(web, "l\u00e1t\u00a0")
    }

    /** Waits for the editable area to show [expected]; fails with what it shows. */
    private fun waitForWebText(web: WebView, expected: String, also: () -> Boolean = { true }) {
        val end = SystemClock.uptimeMillis() + TIMEOUT_MS
        var text: String
        do {
            text = js(web, "Array.from(e.textContent).map(c => c.codePointAt(0)).join(' ')")
                .split(' ').filter { it.isNotEmpty() }.joinToString("") { it.toInt().toChar().toString() }
            if (text == expected && also()) return
            Thread.sleep(100)
        } while (SystemClock.uptimeMillis() < end)
        assertEquals(expected, text)
        assertTrue("the editable area did not get the focus", also())
    }

    private fun js(web: WebView, script: String): String {
        val done = CountDownLatch(1)
        var result = ""
        instrumentation.runOnMainSync {
            web.evaluateJavascript(script) {
                result = it.trim('"')
                done.countDown()
            }
        }
        assertTrue("the page did not answer", done.await(10, TimeUnit.SECONDS))
        return result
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

        // Two quick taps lock capitals. UiDevice.click waits for the screen to
        // settle after each tap, which can take longer than a person's double
        // tap, so the taps are sent straight to the screen, 150 ms apart.
        val shift = key(context.getString(R.string.key_shift)).visibleCenter
        touch(shift.x, shift.y)
        Thread.sleep(150)
        touch(shift.x, shift.y)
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
    fun aSymbolThenSpaceGoesBackToTheLetters() {
        openTryField()
        key(context.getString(R.string.key_symbols)).click()
        assertNotNull("the symbols page did not open", key("!"))
        screenshot("symbols")
        tap("! ")
        // The letters are back without touching ABC.
        tap("a")
        assertEquals("! a", field().text)
        screenshot("letters-after-symbol")
    }

    @Test
    fun fastOverlappingTapsTypeEveryLetter() {
        openTryField()
        // Two thumbs: each key goes down before the one before it comes up,
        // 30 ms apart, as in fast typing (D58).
        val text = "tooi cos meeting "
        val points = text.map { c ->
            key(if (c == ' ') context.getString(R.string.key_space) else c.toString()).visibleCenter
        }
        roll(points)
        device.waitForIdle()
        assertEquals("tôi có meeting ", field().text)
    }

    @Test
    fun aTapInTheGapOrBesideAStillTypesTheNearestKey() {
        openTryField()
        // The bottom edge of q's cell is the drawn gap between the rows.
        val q = key("q").visibleBounds
        touch(q.centerX(), q.bottom - 2)
        device.waitForIdle()
        // Left of a is the half-key space at the row's end.
        val a = key("a").visibleBounds
        touch(a.left - a.width() / 4, a.centerY())
        device.waitForIdle()
        assertEquals("qa", field().text)
    }

    @Test
    fun aTapJustAcrossAnEdgeTypesTheKeyThatFitsTheWord() {
        openTryField()
        tap("nh")
        // Just below u's cell, on j: `nhj` is no word, `nhu` is (D74).
        val u = key("u").visibleBounds
        val j = key("j").visibleBounds
        val x = (maxOf(u.left, j.left) + minOf(u.right, j.right)) / 2
        touch(x, j.top + 2)
        device.waitForIdle()
        assertEquals("nhu", field().text)
        // Deleted and tapped again: exactly the key under the finger.
        key(context.getString(R.string.key_delete)).click()
        device.waitForIdle()
        touch(x, j.top + 2)
        device.waitForIdle()
        assertEquals("nhj", field().text)
    }

    @Test
    fun aNumberFieldGetsTheNumberPad() {
        openTryField()
        setTryFieldType(InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL)
        assertTrue("the letters stayed on screen", device.wait(Until.gone(By.desc("q")), TIMEOUT_MS))
        screenshot("number-pad")
        tap("12.5")
        assertEquals("12.5", field().text)
        // ABC opens the full keyboard; 123 comes back to the pad.
        key(context.getString(R.string.key_letters)).click()
        assertNotNull("ABC did not open the letters", key("q"))
        key(context.getString(R.string.key_number_pad)).click()
        assertTrue("123 did not bring the pad back", device.wait(Until.gone(By.desc("q")), TIMEOUT_MS))
    }

    @Test
    fun aSearchBoxMarkedAsAVisiblePasswordGetsTelex() {
        openTryField()
        // As Shopee's search box says it is (D75).
        setTryFieldType(
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            EditorInfo.IME_ACTION_SEARCH,
        )
        tap("ddoongf hoof ")
        assertEquals("đồng hồ ", field().text)
    }

    @Test
    fun aReactNativeSearchBoxGetsTelex() {
        openTryField()
        // React Native leaves out that the field is text (D76).
        setTryFieldType(InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD, EditorInfo.IME_ACTION_SEARCH)
        tap("ddoongf hoof ")
        assertEquals("đồng hồ ", field().text)
    }

    @Test
    fun keysVibrateWhenThePhonesOwnTouchVibrationIsOff() {
        val records = vibrationsOfOneKeyWith("haptic_feedback_enabled")
        assertTrue("the key did not vibrate: $records", records.any { "finished" in it })
    }

    @Test
    fun keysStayStillWhenAllVibrationIsOff() {
        val records = vibrationsOfOneKeyWith("vibrate_on")
        assertTrue("the key vibrated: $records", records.none { "finished" in it || "cancelled" in it })
    }

    /** Types one key with a system vibration setting off; Android's new records of it (D77). */
    private fun vibrationsOfOneKeyWith(settingOff: String): Set<String> {
        assumeTrue(context.getSystemService(Vibrator::class.java).hasVibrator())
        assumeTrue(Build.VERSION.SDK_INT >= 33)
        device.executeShellCommand("settings put system $settingOff 0")
        try {
            openTryField()
            Thread.sleep(1000)
            val earlier = vibrations()
            tap("a")
            // Long enough for the vibration to end and be recorded.
            Thread.sleep(1500)
            assertEquals("the key was typed", "a", field().text.lowercase())
            return vibrations() - earlier
        } finally {
            device.executeShellCommand("settings put system $settingOff 1")
        }
    }

    /** Android's record of this app's vibrations. */
    private fun vibrations(): Set<String> =
        device.executeShellCommand("dumpsys vibrator_manager").lines().filter { context.packageName in it }.toSet()

    @Test
    fun aPhoneFieldGetsTheDialPad() {
        openTryField()
        setTryFieldType(InputType.TYPE_CLASS_PHONE)
        assertTrue("the letters stayed on screen", device.wait(Until.gone(By.desc("q")), TIMEOUT_MS))
        tap("+84")
        assertEquals("+84", field().text)
    }

    /** D86: the card opens, shows each word, and forgets one or all. */
    @Test
    fun learnedWordsCanBeForgottenOneByOne() {
        val store = LearnedStore(context)
        store.save(
            listOf(
                LearnedWord("max", LearnedWord.Reading.ENGLISH),
                LearnedWord("last", LearnedWord.Reading.VIETNAMESE),
            ),
        )
        try {
            context.startActivity(
                Intent(context, SettingsActivity::class.java)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK),
            )
            assertNotNull("no words", scrollTo(By.desc(context.getString(R.string.learned_open, 2))))
            assertTrue("open before the tap", device.findObject(By.text("last → lát")) == null)
            device.findObject(By.desc(context.getString(R.string.learned_open, 2))).click()
            assertNotNull("last is not listed", scrollTo(By.text("last → lát")))
            assertNotNull("max is not listed", scrollTo(By.text("max → max")))
            screenshot("learned-words")
            scrollTo(By.desc(context.getString(R.string.learned_remove, "last")))!!.click()
            assertTrue("last is still listed", device.wait(Until.gone(By.text("last → lát")), TIMEOUT_MS))
            assertNotNull("max went too", device.findObject(By.text("max → max")))
            assertEquals(listOf("max"), store.load().map { it.word })
        } finally {
            store.clear()
        }
    }

    /** The settings screen scrolled down until [what] shows; null if it is not there. */
    private fun scrollTo(what: BySelector): UiObject2? {
        val page = device.wait(Until.findObject(By.pkg(context.packageName).scrollable(true)), 3_000)
        return page?.scrollUntil(Direction.DOWN, Until.findObject(what))
            ?: device.wait(Until.findObject(what), TIMEOUT_MS)
    }

    private fun touch(x: Int, y: Int) {
        val ui = instrumentation.uiAutomation
        val down = SystemClock.uptimeMillis()
        for ((action, time) in listOf(MotionEvent.ACTION_DOWN to down, MotionEvent.ACTION_UP to down + 60)) {
            val ev = MotionEvent.obtain(down, time, action, x.toFloat(), y.toFloat(), 0)
            ev.source = InputDevice.SOURCE_TOUCHSCREEN
            ui.injectInputEvent(ev, true)
            ev.recycle()
            if (action == MotionEvent.ACTION_DOWN) Thread.sleep(60)
        }
    }

    /** Makes the try-it field a number, phone or date field, as an app would. */
    private fun setTryFieldType(type: Int, action: Int? = null) {
        instrumentation.runOnMainSync {
            val activity = ActivityLifecycleMonitorRegistry.getInstance()
                .getActivitiesInStage(Stage.RESUMED).first()
            val f = activity.findViewById<EditText>(R.id.try_field)
            f.inputType = type
            if (action != null) f.imeOptions = action
            activity.getSystemService(InputMethodManager::class.java).restartInput(f)
        }
        device.waitForIdle()
    }

    /**
     * Rolling taps with two fingers: key i+1 goes down while key i is still
     * held, then key i comes up. Pointer ids alternate 0, 1.
     */
    private fun roll(points: List<android.graphics.Point>) {
        val ui = instrumentation.uiAutomation
        val start = SystemClock.uptimeMillis()
        var t = start
        fun send(action: Int, ids: List<Int>, at: List<android.graphics.Point>) {
            val props = ids.map { id ->
                MotionEvent.PointerProperties().apply {
                    this.id = id
                    toolType = MotionEvent.TOOL_TYPE_FINGER
                }
            }.toTypedArray()
            val coords = at.map { p ->
                MotionEvent.PointerCoords().apply {
                    x = p.x.toFloat()
                    y = p.y.toFloat()
                    pressure = 1f
                    size = 1f
                }
            }.toTypedArray()
            val ev = MotionEvent.obtain(
                start, t, action, ids.size, props, coords, 0, 0, 1f, 1f, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0,
            )
            ui.injectInputEvent(ev, true)
            ev.recycle()
            t += 15
            Thread.sleep(15)
        }
        send(MotionEvent.ACTION_DOWN, listOf(0), listOf(points[0]))
        for (i in 1 until points.size) {
            val held = (i - 1) % 2
            val next = i % 2
            // Pointers sorted by id; the action index is the one that changes.
            val ids = listOf(0, 1)
            val at = if (held == 0) listOf(points[i - 1], points[i]) else listOf(points[i], points[i - 1])
            val nextIndex = ids.indexOf(next)
            val heldIndex = ids.indexOf(held)
            send(MotionEvent.ACTION_POINTER_DOWN or (nextIndex shl MotionEvent.ACTION_POINTER_INDEX_SHIFT), ids, at)
            send(MotionEvent.ACTION_POINTER_UP or (heldIndex shl MotionEvent.ACTION_POINTER_INDEX_SHIFT), ids, at)
            // The held finger is gone: the next event has one pointer.
            if (i == points.size - 1) send(MotionEvent.ACTION_UP, listOf(next), listOf(points[i]))
            else send(MotionEvent.ACTION_MOVE, listOf(next), listOf(points[i]))
        }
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
