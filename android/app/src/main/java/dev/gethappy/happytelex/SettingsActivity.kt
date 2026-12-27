package dev.gethappy.happytelex

import android.app.Activity
import android.app.AlertDialog
import android.content.ComponentName
import android.content.Intent
import android.content.SharedPreferences
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.view.View
import android.widget.Button
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.Switch
import android.widget.TextView
import dev.gethappy.happytelex.core.NativeEngine
import dev.gethappy.happytelex.ime.HappyTelexIme
import dev.gethappy.happytelex.typing.preferredForm

/**
 * The app's only screen: the next setup step (hidden once happyTelex is in
 * use), a field to try it, the key sound and vibration, and the learned
 * words. Opened from the launcher and from the system's keyboard
 * settings.
 */
class SettingsActivity : Activity() {
    private lateinit var store: LearnedStore
    private lateinit var setupCard: View
    private lateinit var setupStep: TextView
    private lateinit var setupNote: TextView
    private lateinit var setupButton: Button
    private lateinit var ready: View
    private lateinit var header: View
    private lateinit var arrow: ImageView
    private lateinit var list: LinearLayout
    private lateinit var learned: TextView
    private lateinit var clear: Button
    private var expanded = false

    // A word was learned in the try-it field, or forgotten here.
    private val learnedListener = SharedPreferences.OnSharedPreferenceChangeListener { _, _ -> refreshLearned() }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)
        store = LearnedStore(this)
        setupCard = findViewById(R.id.setup_card)
        setupStep = findViewById(R.id.setup_step)
        setupNote = findViewById(R.id.setup_note)
        setupButton = findViewById(R.id.setup_button)
        ready = findViewById(R.id.ready)
        learned = findViewById(R.id.learned_title)
        clear = findViewById(R.id.clear_learned)
        val keys = KeyboardSettings(this)
        findViewById<Switch>(R.id.sound_switch).apply {
            isChecked = keys.sound
            setOnCheckedChangeListener { _, on -> keys.sound = on }
        }
        findViewById<Switch>(R.id.vibration_switch).apply {
            isChecked = keys.vibration
            setOnCheckedChangeListener { _, on -> keys.vibration = on }
        }
        header = findViewById(R.id.learned_header)
        arrow = findViewById(R.id.learned_arrow)
        list = findViewById(R.id.learned_list)
        expanded = savedInstanceState?.getBoolean(EXPANDED) == true
        header.setOnClickListener {
            expanded = !expanded
            refreshLearned()
        }
        clear.setOnClickListener { confirmClear() }
        findViewById<TextView>(R.id.version).text = getString(R.string.version_line, appVersion())
    }

    override fun onStart() {
        super.onStart()
        store.prefs.registerOnSharedPreferenceChangeListener(learnedListener)
    }

    override fun onStop() {
        store.prefs.unregisterOnSharedPreferenceChangeListener(learnedListener)
        super.onStop()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putBoolean(EXPANDED, expanded)
    }

    override fun onResume() {
        super.onResume()
        refresh()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        // The keyboard picker is a dialog over this screen.
        if (hasFocus) refresh()
    }

    private fun refresh() {
        val imm = getSystemService(InputMethodManager::class.java)
        val id = ComponentName(this, HappyTelexIme::class.java)
        val enabled = imm?.enabledInputMethodList?.any { it.component == id } == true
        val current = Settings.Secure.getString(contentResolver, Settings.Secure.DEFAULT_INPUT_METHOD)
        val selected = current != null && ComponentName.unflattenFromString(current) == id
        setupCard.visibility = if (selected) View.GONE else View.VISIBLE
        ready.visibility = if (selected) View.VISIBLE else View.GONE
        if (!enabled) {
            setupStep.setText(R.string.step_enable)
            setupNote.setText(R.string.step_enable_note)
            setupButton.setText(R.string.enable_button)
            setupButton.setOnClickListener { startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)) }
        } else if (!selected) {
            setupStep.setText(R.string.step_pick)
            setupNote.setText(R.string.step_pick_note)
            setupButton.setText(R.string.pick_button)
            setupButton.setOnClickListener { imm?.showInputMethodPicker() }
        }
        refreshLearned()
    }

    /** The words in the order of the alphabet, each with a button to forget it (D86). */
    private fun refreshLearned() {
        val words = store.load().sortedBy { it.word }
        val open = expanded && words.isNotEmpty()
        learned.text = getString(R.string.learned_title, words.size)
        arrow.visibility = if (words.isEmpty()) View.GONE else View.VISIBLE
        arrow.rotation = if (open) 180f else 0f
        header.contentDescription = when {
            words.isEmpty() -> null
            open -> getString(R.string.learned_close, words.size)
            else -> getString(R.string.learned_open, words.size)
        }
        header.isClickable = words.isNotEmpty()
        clear.visibility = if (open) View.VISIBLE else View.GONE
        list.visibility = if (open) View.VISIBLE else View.GONE
        list.removeAllViews()
        if (!open) return
        // Its own engine: the keyboard's word is not touched.
        val scratch = NativeEngine.create()
        for (w in words) {
            val row = layoutInflater.inflate(R.layout.row_learned, list, false)
            val form = scratch?.let { preferredForm(w, it) } ?: w.word
            row.findViewById<TextView>(R.id.word).text = getString(R.string.learned_word, w.word, form)
            row.findViewById<View>(R.id.remove).apply {
                contentDescription = getString(R.string.learned_remove, w.word)
                setOnClickListener { store.remove(w.word) }
            }
            list.addView(row)
        }
        scratch?.close()
    }

    private fun confirmClear() {
        AlertDialog.Builder(this)
            .setTitle(R.string.clear_title)
            .setMessage(R.string.clear_message)
            .setPositiveButton(R.string.clear_confirm) { _, _ ->
                store.clear()
            }
            .setNegativeButton(R.string.clear_cancel, null)
            .show()
    }

    private fun appVersion(): String = try {
        packageManager.getPackageInfo(packageName, 0).versionName ?: "?"
    } catch (e: Exception) {
        "?"
    }

    private companion object {
        const val EXPANDED = "learned_expanded"
    }
}
