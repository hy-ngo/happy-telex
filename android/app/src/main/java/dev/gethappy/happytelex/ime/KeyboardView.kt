package dev.gethappy.happytelex.ime

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.ColorStateList
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import dev.gethappy.happytelex.R

/** What the keys do. The keyboard itself handles Shift and the symbols page. */
interface KeyboardListener {
    fun onCharacter(codePoint: Int)
    fun onDelete()
    fun onEnter()
    fun onNextKeyboard()
    fun onPickKeyboard()
}

/**
 * The on-screen keyboard: QWERTY letters, a page of digits and symbols,
 * Shift, Delete (repeats while held), Space, Enter. Built in code, no
 * extra libraries. Long press on Space opens the system keyboard picker.
 */
@SuppressLint("ViewConstructor")
class KeyboardView(context: Context, private val listener: KeyboardListener) : LinearLayout(context) {
    private enum class Shift { OFF, ONCE, LOCKED }

    private var symbols = false
    private var shift = Shift.OFF
    private var lastShiftTap = 0L
    private var enterLabel = "⏎"
    private var spaceLabel = context.getString(R.string.space_label)
    private val handler = Handler(Looper.getMainLooper())

    init {
        orientation = VERTICAL
        setBackgroundColor(context.getColor(R.color.keyboard_background))
        val pad = dp(3)
        setPadding(pad, pad, pad, dp(6))
        rebuild()
    }

    /** Called when a field gets focus. */
    fun configure(startWithSymbols: Boolean, enterLabel: String, passive: Boolean) {
        symbols = startWithSymbols
        shift = Shift.OFF
        this.enterLabel = enterLabel
        spaceLabel = context.getString(if (passive) R.string.space_label_passive else R.string.space_label)
        rebuild()
    }

    private fun rebuild() {
        removeAllViews()
        // Digits stay on top on both pages, as on Samsung's and Google's
        // keyboards, so both pages have the same height.
        row("1234567890".map { charKey(it) })
        if (symbols) {
            row("@#$%&*-+()".map { charKey(it) })
            row("/\\~|<>[]{}".map { charKey(it) })
            row("=\"':;!?_".map { charKey(it) } + deleteKey(2f))
        } else {
            row("qwertyuiop".map { charKey(it) })
            row(listOf(spacer(0.5f)) + "asdfghjkl".map { charKey(it) } + spacer(0.5f))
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

    private fun row(keys: List<View>) {
        val r = LinearLayout(context)
        r.orientation = HORIZONTAL
        keys.forEach { r.addView(it) }
        addView(r, LayoutParams(LayoutParams.MATCH_PARENT, dp(KEY_HEIGHT_DP)))
    }

    // ---- keys --------------------------------------------------------------

    private fun charKey(c: Char): View {
        val upper = !symbols && shift != Shift.OFF
        val shown = if (upper) c.uppercaseChar() else c
        return key(shown.toString(), c.toString(), 1f) {
            listener.onCharacter(shown.code)
            if (shift == Shift.ONCE) {
                shift = Shift.OFF
                rebuild()
            }
        }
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
        var downAt = 0L
        val v = iconKey(icon, description, 1.5f) {
            // Time the double tap by when the finger touched, not by when this
            // code runs, so a slow phone does not miss it.
            val now = if (downAt > 0) downAt else SystemClock.uptimeMillis()
            shift = when {
                shift == Shift.ONCE && now - lastShiftTap < DOUBLE_TAP_MS -> Shift.LOCKED
                shift == Shift.OFF -> Shift.ONCE
                else -> Shift.OFF
            }
            lastShiftTap = now
            rebuild()
        }
        v.setOnTouchListener { _, ev ->
            if (ev.actionMasked == MotionEvent.ACTION_DOWN) downAt = ev.eventTime
            false
        }
        return v
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun deleteKey(weight: Float): View {
        val v = key("⌫", context.getString(R.string.key_delete), weight, special = true) { listener.onDelete() }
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
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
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
        val label = if (symbols) "ABC" else "?123"
        return key(label, context.getString(if (symbols) R.string.key_letters else R.string.key_symbols), 1.5f, special = true) {
            symbols = !symbols
            shift = Shift.OFF
            rebuild()
        }
    }

    /** Always shown: the one way out of this keyboard that does not depend on the phone. */
    private fun globeKey(): View {
        val v = key("🌐", context.getString(R.string.key_next_keyboard), 1f, special = true) { listener.onNextKeyboard() }
        v.setOnLongClickListener {
            listener.onPickKeyboard()
            true
        }
        return v
    }

    private fun spaceKey(weight: Float): View {
        val v = key(spaceLabel, context.getString(R.string.key_space), weight, small = true) {
            listener.onCharacter(' '.code)
        }
        v.setOnLongClickListener {
            listener.onPickKeyboard()
            true
        }
        return v
    }

    private fun enterKey(): View =
        key(enterLabel, context.getString(R.string.key_enter), 1.5f, special = true, small = enterLabel.length > 1) {
            listener.onEnter()
        }

    private fun spacer(weight: Float): View = View(context).also {
        it.layoutParams = LayoutParams(0, LayoutParams.MATCH_PARENT, weight)
    }

    private fun iconKey(icon: Int, description: String, weight: Float, onPress: () -> Unit): ImageView {
        val v = ImageView(context)
        v.setImageResource(icon)
        v.imageTintList = ColorStateList.valueOf(context.getColor(R.color.key_text))
        v.scaleType = ImageView.ScaleType.CENTER
        style(v, description, weight, special = true, onPress)
        return v
    }

    private fun key(
        label: String,
        description: String,
        weight: Float,
        special: Boolean = false,
        small: Boolean = false,
        onPress: () -> Unit,
    ): TextView {
        val v = TextView(context)
        v.text = label
        v.gravity = Gravity.CENTER
        v.isSingleLine = true
        v.setTextColor(context.getColor(R.color.key_text))
        v.setTextSize(TypedValue.COMPLEX_UNIT_SP, if (small) 14f else 20f)
        style(v, description, weight, special, onPress)
        return v
    }

    private fun style(v: View, description: String, weight: Float, special: Boolean, onPress: () -> Unit) {
        v.contentDescription = description
        v.setBackgroundResource(if (special) R.drawable.key_special else R.drawable.key)
        v.isClickable = true
        v.setOnClickListener {
            it.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
            onPress()
        }
        val lp = LayoutParams(0, LayoutParams.MATCH_PARENT, weight)
        val m = dp(3)
        lp.setMargins(m, m, m, m)
        v.layoutParams = lp
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density + 0.5f).toInt()

    override fun onDetachedFromWindow() {
        handler.removeCallbacksAndMessages(null)
        super.onDetachedFromWindow()
    }

    companion object {
        private const val KEY_HEIGHT_DP = 50
        private const val DOUBLE_TAP_MS = 400L
        private const val REPEAT_DELAY_MS = 400L
        private const val REPEAT_INTERVAL_MS = 50L
    }
}
