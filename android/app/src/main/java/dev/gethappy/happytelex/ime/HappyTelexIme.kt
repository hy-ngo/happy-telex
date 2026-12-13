package dev.gethappy.happytelex.ime

import android.content.SharedPreferences
import android.content.res.Configuration
import android.graphics.drawable.ColorDrawable
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.text.InputType
import android.view.View
import android.view.WindowInsetsController
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import dev.gethappy.happytelex.LearnedStore
import dev.gethappy.happytelex.R
import dev.gethappy.happytelex.core.Engine
import dev.gethappy.happytelex.core.NativeEngine
import dev.gethappy.happytelex.core.PassiveEngine
import dev.gethappy.happytelex.typing.TypingSession

/**
 * The happyTelex keyboard (SPEC section 7, D53). Android gives an input
 * method its own keys, so Telex runs on the keys of this keyboard: there is
 * no system-wide hook as on the Mac.
 */
class HappyTelexIme : InputMethodService(), KeyboardListener {
    private var native: NativeEngine? = null
    private lateinit var engine: Engine
    private lateinit var store: LearnedStore
    private lateinit var session: TypingSession
    private var keyboard: KeyboardView? = null

    // Another screen (the settings page) cleared the learned words.
    private val learnedListener = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        if (key == LearnedStore.KEY && !store.isOwnWrite()) engine.loadLearned(store.load())
    }

    override fun onCreate() {
        super.onCreate()
        native = NativeEngine.create()
        engine = native ?: PassiveEngine
        store = LearnedStore(this)
        engine.loadLearned(store.load())
        store.prefs.registerOnSharedPreferenceChangeListener(learnedListener)
        val editor = InputConnectionEditor({ currentInputConnection }, { currentInputEditorInfo })
        session = TypingSession(engine, editor, onLearnedChanged = { store.save(it) })
    }

    override fun onDestroy() {
        store.prefs.unregisterOnSharedPreferenceChangeListener(learnedListener)
        native?.close()
        native = null
        super.onDestroy()
    }

    override fun onCreateInputView(): View = KeyboardView(this, this).also { keyboard = it }

    override fun onStartInput(attribute: EditorInfo?, restarting: Boolean) {
        super.onStartInput(attribute, restarting)
        val info = attribute ?: EditorInfo()
        session.startInput(info.initialSelStart, info.initialSelEnd, passive = isPassive(info))
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        matchNavigationBar()
        val i = info ?: EditorInfo()
        val cls = i.inputType and InputType.TYPE_MASK_CLASS
        keyboard?.configure(
            pad = when (cls) {
                InputType.TYPE_CLASS_NUMBER -> Pad.NUMBER
                InputType.TYPE_CLASS_PHONE -> Pad.PHONE
                InputType.TYPE_CLASS_DATETIME -> Pad.DATETIME
                else -> null
            },
            enterIcon = enterIcon(i),
            enterDescription = enterDescription(i),
            passive = isPassive(i),
        )
    }

    override fun onFinishInput() {
        session.finishInput()
        super.onFinishInput()
    }

    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)
        session.onSelectionChanged(newSelStart, newSelEnd)
    }

    /**
     * The bar under the keys (Android's hide-keyboard and switch-keyboard
     * buttons) takes the keyboard's colour, with dark buttons on the light
     * keyboard and light ones on the dark keyboard. Android drew them light
     * grey on light grey (owner report, D59).
     */
    @Suppress("DEPRECATION")
    private fun matchNavigationBar() {
        val w = window?.window ?: return
        val color = getColor(R.color.keyboard_background)
        w.decorView.background = ColorDrawable(color)
        w.navigationBarColor = color
        val light = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) != Configuration.UI_MODE_NIGHT_YES
        if (Build.VERSION.SDK_INT >= 30) {
            w.insetsController?.setSystemBarsAppearance(
                if (light) WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS else 0,
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS,
            )
        } else {
            val flags = w.decorView.systemUiVisibility
            w.decorView.systemUiVisibility = if (light) {
                flags or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
            } else {
                flags and View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR.inv()
            }
        }
    }

    // ---- keys --------------------------------------------------------------

    override fun onCharacter(codePoint: Int) = session.onCharacter(codePoint)

    override fun chooseKey(near: IntArray) = session.chooseKey(near)

    override fun onDelete() = session.onDelete()

    override fun onEnter() = session.onEnter()

    override fun onNextKeyboard() {
        // With only this keyboard turned on there is no "next": show the list.
        if (!shouldOfferSwitchingToNextInputMethod() || !switchToNextInputMethod(false)) onPickKeyboard()
    }

    override fun onPickKeyboard() {
        getSystemService(InputMethodManager::class.java)?.showInputMethodPicker()
    }

    /** Icons as on Google's keyboard; the screen reader reads the action's name. */
    private fun enterIcon(info: EditorInfo): Int = when (InputConnectionEditor.editorAction(info)) {
        EditorInfo.IME_ACTION_SEND -> R.drawable.ic_send
        EditorInfo.IME_ACTION_SEARCH -> R.drawable.ic_search
        EditorInfo.IME_ACTION_GO, EditorInfo.IME_ACTION_NEXT -> R.drawable.ic_next
        EditorInfo.IME_ACTION_DONE -> R.drawable.ic_done
        EditorInfo.IME_ACTION_PREVIOUS -> R.drawable.ic_previous
        else -> R.drawable.ic_enter
    }

    private fun enterDescription(info: EditorInfo): String = getString(
        when (InputConnectionEditor.editorAction(info)) {
            EditorInfo.IME_ACTION_SEND -> R.string.enter_send
            EditorInfo.IME_ACTION_SEARCH -> R.string.enter_search
            EditorInfo.IME_ACTION_GO -> R.string.enter_go
            EditorInfo.IME_ACTION_NEXT -> R.string.enter_next
            EditorInfo.IME_ACTION_DONE -> R.string.enter_done
            EditorInfo.IME_ACTION_PREVIOUS -> R.string.enter_previous
            else -> R.string.key_enter
        },
    )

    companion object {
        /**
         * SPEC 6 rule 3: no Telex in password fields. Number, phone and date
         * fields get none either: they hold no words.
         */
        fun isPassive(info: EditorInfo): Boolean {
            val type = info.inputType
            val cls = type and InputType.TYPE_MASK_CLASS
            val variation = type and InputType.TYPE_MASK_VARIATION
            if (cls != InputType.TYPE_CLASS_TEXT) return type != InputType.TYPE_NULL
            return variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
                variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD ||
                variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD
        }
    }
}
