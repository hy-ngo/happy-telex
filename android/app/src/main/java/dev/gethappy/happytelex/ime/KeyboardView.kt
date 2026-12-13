package dev.gethappy.happytelex.ime

import android.annotation.SuppressLint
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.res.ColorStateList
import android.graphics.PointF
import android.graphics.drawable.InsetDrawable
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import android.os.SystemClock
import android.util.SparseArray
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import dev.gethappy.happytelex.KeyboardSettings
import dev.gethappy.happytelex.R
import dev.gethappy.happytelex.typing.KeyCell
import dev.gethappy.happytelex.typing.NearKeys

/** The number pad a field gets, from the kind of field the app declares (D61). */
enum class Pad { NUMBER, PHONE, DATETIME }

/** What the keys do. The keyboard itself handles Shift and the symbols page. */
interface KeyboardListener {
    fun onCharacter(codePoint: Int)

    /** The letter a tap near a key's edge means: one of [near], whose first is the key hit (D74). */
    fun chooseKey(near: IntArray): Int
    fun onDelete()
    fun onEnter()
    fun onNextKeyboard()
    fun onPickKeyboard()
}

/**
 * The on-screen keyboard: QWERTY letters, a page of digits and symbols, a
 * number pad for number, phone and date fields (D61),
 * Shift, Delete (repeats while held), Space, Enter. Built in code, no
 * extra libraries. Long press on Space opens the system keyboard picker.
 * Colours, key sizes and key sounds follow Google's keyboard (D54).
 */
@SuppressLint("ViewConstructor")
class KeyboardView(context: Context, private val listener: KeyboardListener) : LinearLayout(context) {
    private enum class Shift { OFF, ONCE, LOCKED }

    private var symbols = false

    /** The field's number pad, or null for a text field (D61). */
    private var pad: Pad? = null

    /** The number pad is on screen (a number field, until ABC is pressed). */
    private var onPad = false

    /** Something was typed on the symbols page since it opened. */
    private var typedOnSymbols = false
    private var shift = Shift.OFF
    private var lastShiftTap = 0L

    /** When the finger last touched a key (for the Shift double tap). */
    private var lastDownAt = 0L
    private var enterIcon = R.drawable.ic_enter
    private var enterDescription = context.getString(R.string.key_enter)
    private val audio = context.getSystemService(AudioManager::class.java)

    /**
     * Read once and then kept up to date by the system's broadcast: asking
     * AudioManager on every key is a call to another process, and it made
     * typing feel slow (owner report, D55).
     */
    private var soundOn = false

    /**
     * The switches on the settings screen (D58). Read on each key (an
     * in-memory lookup), so a change shows at once in the try-it field.
     */
    private val settings = KeyboardSettings(context)
    private val ringerReceiver = object : BroadcastReceiver() {
        override fun onReceive(c: Context?, i: Intent?) = readRinger()
    }
    private var spaceLabel = context.getString(R.string.space_label)
    private val handler = Handler(Looper.getMainLooper())

    /** The letter keys on screen, for taps near their edges (D74). Before `init`, which builds the keys. */
    private val letterKeys = ArrayList<Pair<Char, View>>()

    init {
        orientation = VERTICAL
        setBackgroundColor(context.getColor(R.color.keyboard_background))
        // Small: the gaps between keys are drawn inside each key's touch
        // area (D58), so they already leave room at the edges.
        setPadding(dp(1), dp(1), dp(1), dp(3))
        rebuild()
    }

    /** Called when a field gets focus. */
    fun configure(pad: Pad?, enterIcon: Int, enterDescription: String, passive: Boolean) {
        this.pad = pad
        onPad = pad != null
        symbols = false
        typedOnSymbols = false
        shift = Shift.OFF
        this.enterIcon = enterIcon
        this.enterDescription = enterDescription
        spaceLabel = context.getString(if (passive) R.string.space_label_passive else R.string.space_label)
        rebuild()
    }

    private var rebuildPending = false

    /**
     * From a key's touch: rebuild right after Android has finished handing
     * the touch to that key, not while it is still doing so.
     */
    private fun rebuildSoon() {
        if (rebuildPending) return
        rebuildPending = true
        handler.post {
            rebuildPending = false
            rebuild()
        }
    }

    private fun rebuild() {
        removeAllViews()
        letterKeys.clear()
        val p = pad
        if (onPad && p != null) {
            numberPad(p)
            return
        }
        // Digits stay on top on both pages, as on Samsung's and Google's
        // keyboards, so both pages have the same height.
        row("1234567890".map { charKey(it) })
        if (symbols) {
            row("@#$%&*-+()".map { charKey(it) })
            row("/\\~|<>[]{}".map { charKey(it) })
            row("=\"':;!?_".map { charKey(it) } + deleteKey(2f))
        } else {
            row("qwertyuiop".map { charKey(it) })
            // The half key at each end types a and l, as on Google's keyboard.
            val keys = "asdfghjkl".map { charKey(it) }
            row(listOf(spacer(0.5f, keys.first())) + keys + spacer(0.5f, keys.last()))
            row(listOf(shiftKey()) + "zxcvbnm".map { charKey(it) } + deleteKey(1.5f))
        }
        val bottom = ArrayList<View>()
        bottom.add(layerKey())
        bottom.add(globeKey())
        bottom.add(charKey(','))
        bottom.add(spaceKey(4f))
        bottom.add(charKey('.'))
        bottom.add(enterKey())
        row(bottom)
    }

    /**
     * Digits in a 3 by 3 grid with 0 below, as on a phone dial and on
     * Google's keyboard, and the few signs the kind of field needs (D61).
     * ABC opens the full keyboard for a field that wrongly says it takes
     * only numbers. Four rows as tall as the full keyboard's five.
     */
    private fun numberPad(p: Pad) {
        val signs = when (p) {
            Pad.NUMBER -> "-,."
            Pad.PHONE -> "+*#"
            Pad.DATETIME -> "/:-"
        }
        val h = KEY_HEIGHT_DP * 5 / 4
        row("123".map { padKey(it) } + padKey(signs[0], special = true), h)
        row("456".map { padKey(it) } + padKey(signs[1], special = true), h)
        row("789".map { padKey(it) } + deleteKey(1f), h)
        row(listOf(lettersKey(), padKey('0'), padKey(signs[2], special = true), enterKey(1f)), h)
    }

    private fun padKey(c: Char, special: Boolean = false): View {
        val v = key(c.toString(), c.toString(), 1f, special = special) { listener.onCharacter(c.code) }
        v.setTextSize(TypedValue.COMPLEX_UNIT_SP, 26f)
        return v
    }

    /** On the number pad: the full keyboard. */
    private fun lettersKey(): View =
        key("ABC", context.getString(R.string.key_letters), 1f, special = true, small = true) {
            onPad = false
            symbols = false
            shift = Shift.OFF
            rebuildSoon()
        }

    private fun row(keys: List<View>, heightDp: Int = KEY_HEIGHT_DP) {
        val r = LinearLayout(context)
        r.orientation = HORIZONTAL
        keys.forEach { r.addView(it) }
        addView(r, LayoutParams(LayoutParams.MATCH_PARENT, dp(heightDp)))
    }

    // ---- keys --------------------------------------------------------------

    private fun charKey(c: Char): View {
        val upper = !symbols && shift != Shift.OFF
        val shown = if (upper) c.uppercaseChar() else c
        if (symbols || c !in 'a'..'z') return key(shown.toString(), c.toString(), 1f) { type(shown) }
        lateinit var v: View
        v = key(shown.toString(), c.toString(), 1f, onTap = { x, y -> type(meant(shown, v, x, y)) }) { type(shown) }
        letterKeys.add(shown to v)
        return v
    }

    private fun type(c: Char) {
        listener.onCharacter(c.code)
        if (symbols) typedOnSymbols = true
        if (shift == Shift.ONCE) {
            shift = Shift.OFF
            rebuildSoon()
        }
    }

    /**
     * The letter a tap means (D74): [c], the key hit, unless the finger landed
     * within a few dp of another letter and only that one can go on the word.
     * [x] and [y] are where the finger landed, inside key [v].
     */
    private fun meant(c: Char, v: View, x: Float, y: Float): Char {
        val row = v.parent as? View ?: return c
        val cells = letterKeys.mapNotNull { (letter, k) ->
            val r = k.parent as? View ?: return@mapNotNull null
            KeyCell(
                letter,
                (r.left + k.left).toFloat(),
                (r.top + k.top).toFloat(),
                (r.left + k.right).toFloat(),
                (r.top + k.bottom).toFloat(),
            )
        }
        val near = NearKeys.around(c, row.left + v.left + x, row.top + v.top + y, cells, dp(NearKeys.EDGE_DP).toFloat())
        if (near.size == 1) return c
        return listener.chooseKey(IntArray(near.size) { near[it].code }).toChar()
    }

    private fun shiftKey(): View {
        // Drawn icons, not the ⇧ character, which looks different on every
        // phone: outline when off, filled when on, filled with a bar for caps lock.
        val icon = when (shift) {
            Shift.OFF -> R.drawable.ic_shift_off
            Shift.ONCE -> R.drawable.ic_shift_on
            Shift.LOCKED -> R.drawable.ic_shift_locked
        }
        val description = context.getString(
            when (shift) {
                Shift.OFF -> R.string.key_shift
                Shift.ONCE -> R.string.key_shift_on
                Shift.LOCKED -> R.string.key_shift_locked
            },
        )
        return iconKey(icon, description, 1.5f) {
            // Time the double tap by when the finger touched, not by when this
            // code runs, so a slow phone does not miss it.
            val now = if (lastDownAt > 0) lastDownAt else SystemClock.uptimeMillis()
            shift = when {
                shift == Shift.ONCE && now - lastShiftTap < DOUBLE_TAP_MS -> Shift.LOCKED
                shift == Shift.OFF -> Shift.ONCE
                else -> Shift.OFF
            }
            lastShiftTap = now
            rebuildSoon()
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun deleteKey(weight: Float): View {
        val v = iconKey(R.drawable.ic_delete, context.getString(R.string.key_delete), weight) { listener.onDelete() }
        // Held down: delete again and again. Screen readers still use the click.
        val repeat = object : Runnable {
            override fun run() {
                listener.onDelete()
                handler.postDelayed(this, REPEAT_INTERVAL_MS)
            }
        }
        v.setOnTouchListener { view, ev ->
            when (ev.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    view.isPressed = true
                    feedback(view, AudioManager.FX_KEYPRESS_DELETE)
                    listener.onDelete()
                    handler.postDelayed(repeat, REPEAT_DELAY_MS)
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    view.isPressed = false
                    handler.removeCallbacks(repeat)
                }
            }
            true
        }
        return v
    }

    private fun layerKey(): View {
        // In a number field the letters page leads back to the number pad.
        if (pad != null && !symbols) {
            return key("123", context.getString(R.string.key_number_pad), 1.5f, special = true, small = true) {
                onPad = true
                rebuildSoon()
            }
        }
        // "!#1" as on Samsung's keyboard (owner request), in small type.
        val label = if (symbols) "ABC" else "!#1"
        val description = context.getString(if (symbols) R.string.key_letters else R.string.key_symbols)
        return key(label, description, 1.5f, special = true, small = true) {
            symbols = !symbols
            typedOnSymbols = false
            shift = Shift.OFF
            rebuildSoon()
        }
    }

    /** Always shown: the one way out of this keyboard that does not depend on the phone. */
    private fun globeKey(): View {
        // A drawn globe in the key colour: the 🌐 emoji is blue on most phones.
        return iconKey(
            R.drawable.ic_globe,
            context.getString(R.string.key_next_keyboard),
            1f,
            onLongPress = listener::onPickKeyboard,
        ) { listener.onNextKeyboard() }
    }

    private fun spaceKey(weight: Float): View {
        return key(
            spaceLabel,
            context.getString(R.string.key_space),
            weight,
            small = true,
            sound = AudioManager.FX_KEYPRESS_SPACEBAR,
            onLongPress = listener::onPickKeyboard,
        ) {
            listener.onCharacter(' '.code)
            // A symbol, then space: back to the letters, as on Google's and
            // Samsung's keyboards (owner request).
            if (symbols && typedOnSymbols) {
                symbols = false
                typedOnSymbols = false
                rebuildSoon()
            }
        }
    }

    /** A drawn icon for the field's action, on the accent colour, as on Google's keyboard. */
    private fun enterKey(weight: Float = 1.5f): View {
        val v = ImageView(context)
        v.setImageResource(enterIcon)
        v.imageTintList = ColorStateList.valueOf(context.getColor(R.color.key_action_text))
        v.scaleType = ImageView.ScaleType.CENTER
        style(v, enterDescription, weight, R.drawable.key_action, AudioManager.FX_KEYPRESS_RETURN, null, null) { listener.onEnter() }
        return v
    }

    /** Empty space whose touches go to [key]. */
    @SuppressLint("ClickableViewAccessibility")
    private fun spacer(weight: Float, key: View): View = View(context).also {
        it.layoutParams = LayoutParams(0, LayoutParams.MATCH_PARENT, weight)
        it.setOnTouchListener { space, ev ->
            // Where the finger is as the key sees it (D74).
            val dx = (space.left - key.left).toFloat()
            ev.offsetLocation(dx, 0f)
            key.dispatchTouchEvent(ev).also { ev.offsetLocation(-dx, 0f) }
        }
    }

    private fun iconKey(
        icon: Int,
        description: String,
        weight: Float,
        onLongPress: (() -> Unit)? = null,
        onPress: () -> Unit,
    ): ImageView {
        val v = ImageView(context)
        v.setImageResource(icon)
        v.imageTintList = ColorStateList.valueOf(context.getColor(R.color.key_text))
        v.scaleType = ImageView.ScaleType.CENTER
        style(v, description, weight, R.drawable.key_special, AudioManager.FX_KEYPRESS_STANDARD, onLongPress, null, onPress)
        return v
    }

    private fun key(
        label: String,
        description: String,
        weight: Float,
        special: Boolean = false,
        small: Boolean = false,
        sound: Int = AudioManager.FX_KEYPRESS_STANDARD,
        onLongPress: (() -> Unit)? = null,
        onTap: ((x: Float, y: Float) -> Unit)? = null,
        onPress: () -> Unit,
    ): TextView {
        val v = TextView(context)
        v.text = label
        v.gravity = Gravity.CENTER
        v.isSingleLine = true
        v.setTextColor(context.getColor(R.color.key_text))
        v.setTextSize(TypedValue.COMPLEX_UNIT_SP, if (small) 15f else 22f)
        style(v, description, weight, if (special) R.drawable.key_special else R.drawable.key, sound, onLongPress, onTap, onPress)
        return v
    }

    /**
     * Key touch, handled here rather than by Android's click (D57): the key
     * lights up, vibrates and clicks the moment the finger lands, and types
     * when the finger lifts, as on Google's keyboard. A finger that slides a
     * little off the key still types it. Screen readers use the click.
     * [onTap], when given, runs instead of [onPress] for a finger and gets
     * the point in the key where the finger landed (D74).
     */
    @SuppressLint("ClickableViewAccessibility")
    private fun style(
        v: View,
        description: String,
        weight: Float,
        background: Int,
        sound: Int,
        onLongPress: (() -> Unit)?,
        onTap: ((x: Float, y: Float) -> Unit)?,
        onPress: () -> Unit,
    ) {
        v.contentDescription = description
        // The gap between keys is drawn, not left empty: a tap that lands
        // in it still types the nearest key (D58). Narrow between keys in a
        // row, wider between rows, as on Google's keyboard.
        v.background = InsetDrawable(context.getDrawable(background), dp(3), dp(5), dp(3), dp(5))
        v.isClickable = true
        v.setOnClickListener {
            feedback(it, sound)
            onPress()
        }
        var longFired = false
        // Where each finger on this key landed, by pointer id: the key is
        // chosen when the finger lifts, after the letters before it are typed.
        val landed = SparseArray<PointF>(2)
        val long = Runnable {
            longFired = true
            v.isPressed = false
            onLongPress?.invoke()
        }
        v.setOnTouchListener { view, ev ->
            when (ev.actionMasked) {
                // A second finger on a key already held (a fast double
                // letter with two thumbs) is a tap of its own.
                MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                    lastDownAt = ev.eventTime
                    if (onTap != null) {
                        val i = ev.actionIndex
                        landed.put(ev.getPointerId(i), PointF(ev.getX(i), ev.getY(i)))
                    }
                    longFired = false
                    view.isPressed = true
                    feedback(view, sound)
                    if (onLongPress != null) handler.postDelayed(long, LONG_PRESS_MS)
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                    handler.removeCallbacks(long)
                    view.isPressed = false
                    val id = ev.getPointerId(ev.actionIndex)
                    val at = landed.get(id)
                    landed.remove(id)
                    if (!longFired) {
                        if (onTap != null && at != null) onTap(at.x, at.y) else onPress()
                    }
                }
                MotionEvent.ACTION_CANCEL -> {
                    landed.clear()
                    handler.removeCallbacks(long)
                    view.isPressed = false
                }
            }
            true
        }
        v.layoutParams = LayoutParams(0, LayoutParams.MATCH_PARENT, weight)
    }

    /**
     * A short vibration and the phone's own key click, played quietly. It is
     * silent when the phone is on silent or vibrate, and follows the system
     * volume.
     */
    private fun feedback(v: View, sound: Int) {
        if (settings.vibration) v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
        if (!settings.sound) return
        // On its own thread: on some phones the call waits for Android's
        // sound service, and the keyboard must not wait with it.
        val a = audio ?: return
        if (soundOn) clickThread.post { a.playSoundEffect(sound, CLICK_VOLUME) }
    }

    private fun readRinger() {
        soundOn = audio?.ringerMode == AudioManager.RINGER_MODE_NORMAL
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        readRinger()
        val filter = IntentFilter(AudioManager.RINGER_MODE_CHANGED_ACTION)
        if (Build.VERSION.SDK_INT >= 33) {
            context.registerReceiver(ringerReceiver, filter, Context.RECEIVER_NOT_EXPORTED)
        } else {
            context.registerReceiver(ringerReceiver, filter)
        }
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density + 0.5f).toInt()

    override fun onDetachedFromWindow() {
        context.unregisterReceiver(ringerReceiver)
        handler.removeCallbacksAndMessages(null)
        rebuildPending = false
        super.onDetachedFromWindow()
    }

    companion object {
        private const val KEY_HEIGHT_DP = 54
        private const val DOUBLE_TAP_MS = 400L
        private const val REPEAT_DELAY_MS = 400L
        private const val REPEAT_INTERVAL_MS = 50L

        /**
         * Volume of the key click, 0 to 1 on top of the system volume. -1
         * (Android's default) was much too loud on a Samsung phone; 0.1 is
         * about a fifth of that.
         */
        private const val CLICK_VOLUME = 0.1f

        private val LONG_PRESS_MS = ViewConfiguration.getLongPressTimeout().toLong()

        /** One thread for key clicks, for the life of the keyboard's process. */
        private val clickThread: Handler by lazy {
            Handler(HandlerThread("happytelex-click").apply { start() }.looper)
        }
    }
}
