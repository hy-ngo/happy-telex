package dev.gethappy.happytelex

import android.app.Activity
import android.app.AlertDialog
import android.app.StatusBarManager
import android.content.ComponentName
import android.content.Intent
import android.graphics.drawable.Icon
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.view.View
import android.widget.Button
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast
import dev.gethappy.happytelex.ime.HappyTelexIme
import dev.gethappy.happytelex.switcher.KeyboardTileService

/**
 * The app's only screen: the next setup step (hidden once happyTelex is in
 * use), a field to try it, the way back from other keyboards, and the
 * learned words. Opened from the launcher and from the system's keyboard
 * settings.
 */
class SettingsActivity : Activity() {
    private lateinit var store: LearnedStore
    private lateinit var setupCard: View
    private lateinit var setupStep: TextView
    private lateinit var setupNote: TextView
    private lateinit var setupButton: Button
    private lateinit var ready: View
    private lateinit var learned: TextView
    private lateinit var clear: Button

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
        findViewById<Button>(R.id.add_tile_button).setOnClickListener { addTile() }
        clear.setOnClickListener { confirmClear() }
        findViewById<TextView>(R.id.version).text = getString(R.string.version_line, appVersion())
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
        val n = store.count()
        learned.text = getString(R.string.learned_title, n)
        clear.visibility = if (n > 0) View.VISIBLE else View.GONE
    }

    /** Android 13 and later can add the tile with one tap; older phones need the steps. */
    private fun addTile() {
        if (Build.VERSION.SDK_INT >= 33) {
            val bar = getSystemService(StatusBarManager::class.java)
            if (bar != null) {
                bar.requestAddTileService(
                    ComponentName(this, KeyboardTileService::class.java),
                    getString(R.string.tile_label),
                    Icon.createWithResource(this, R.drawable.ic_tile_keyboard),
                    mainExecutor,
                ) { result ->
                    when (result) {
                        StatusBarManager.TILE_ADD_REQUEST_RESULT_TILE_ADDED,
                        StatusBarManager.TILE_ADD_REQUEST_RESULT_TILE_ALREADY_ADDED,
                        -> toast(R.string.add_tile_done)
                        StatusBarManager.TILE_ADD_REQUEST_RESULT_TILE_NOT_ADDED -> Unit
                        else -> toast(R.string.add_tile_manual)
                    }
                }
                return
            }
        }
        toast(R.string.add_tile_manual)
    }

    private fun toast(text: Int) = Toast.makeText(this, text, Toast.LENGTH_LONG).show()

    private fun confirmClear() {
        AlertDialog.Builder(this)
            .setTitle(R.string.clear_title)
            .setMessage(R.string.clear_message)
            .setPositiveButton(R.string.clear_confirm) { _, _ ->
                store.clear()
                refresh()
            }
            .setNegativeButton(R.string.clear_cancel, null)
            .show()
    }

    private fun appVersion(): String = try {
        packageManager.getPackageInfo(packageName, 0).versionName ?: "?"
    } catch (e: Exception) {
        "?"
    }
}
