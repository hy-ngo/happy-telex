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
import android.widget.Button
import android.widget.TextView
import android.widget.Toast
import dev.gethappy.happytelex.ime.HappyTelexIme
import dev.gethappy.happytelex.switcher.KeyboardTileService

/**
 * The app's only screen: how to turn the keyboard on, a field to try it,
 * and the learned words. Opened from the launcher and from the system's
 * keyboard settings.
 */
class SettingsActivity : Activity() {
    private lateinit var store: LearnedStore
    private lateinit var status: TextView
    private lateinit var learned: TextView
    private lateinit var clear: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)
        store = LearnedStore(this)
        status = findViewById(R.id.status)
        learned = findViewById(R.id.learned_count)
        clear = findViewById(R.id.clear_learned)

        findViewById<Button>(R.id.enable_button).setOnClickListener {
            startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
        }
        findViewById<Button>(R.id.pick_button).setOnClickListener {
            getSystemService(InputMethodManager::class.java)?.showInputMethodPicker()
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
        status.setText(
            when {
                selected -> R.string.status_ready
                enabled -> R.string.status_enabled
                else -> R.string.status_off
            },
        )
        val n = store.count()
        learned.text = if (n == 0) getString(R.string.learned_empty) else getString(R.string.learned_count, n)
        clear.isEnabled = n > 0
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
