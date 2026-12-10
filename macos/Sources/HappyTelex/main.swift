import AppKit
import ApplicationServices
import HappyTelexKit
import os

/// Background app: asks for Accessibility permission, then runs the shell.
/// The menu bar item here is the bare minimum to quit; the real menu
/// (excluded apps, learned words, launch at login) is P2-02.
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let log = Logger(subsystem: "app.happytelex", category: "app")
    private var shell: Shell?
    private var statusItem: NSStatusItem?
    private var permissionTimer: Timer?

    func applicationDidFinishLaunching(_ notification: Notification) {
        setUpStatusItem()
        if AXIsProcessTrusted() {
            startShell()
        } else {
            askForPermission()
        }
    }

    private func setUpStatusItem() {
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if let image = Bundle.main.image(forResource: "MenuBarIcon") {
            image.isTemplate = true
            item.button?.image = image
        } else {
            item.button?.title = "HT"
        }
        let menu = NSMenu()
        menu.addItem(NSMenuItem(title: "Quit Happy Telex", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"))
        item.menu = menu
        statusItem = item
    }

    /// First launch: explain why, open the system prompt, then wait until
    /// the user has ticked Happy Telex in Privacy & Security > Accessibility.
    private func askForPermission() {
        NSApp.activate(ignoringOtherApps: true)
        let alert = NSAlert()
        alert.messageText = "Happy Telex needs Accessibility permission"
        alert.informativeText = """
            Happy Telex reads the keys you type so it can turn Telex into Vietnamese, \
            and types the corrected letters for you. macOS only allows this for apps \
            you list under System Settings > Privacy & Security > Accessibility.

            Nothing you type is saved or sent anywhere. The only file Happy Telex \
            writes is the list of words you taught it with the Delete key.

            Turn on Happy Telex in that list. It starts working right away.
            """
        alert.addButton(withTitle: "Open System Settings")
        alert.addButton(withTitle: "Quit")
        if alert.runModal() == .alertSecondButtonReturn {
            NSApp.terminate(nil)
            return
        }
        // Shows the system prompt and adds the app to the list.
        let options = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
        permissionTimer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            guard AXIsProcessTrusted() else { return }
            self?.permissionTimer?.invalidate()
            self?.permissionTimer = nil
            self?.startShell()
        }
    }

    private func startShell() {
        var store: LearnedStore?
        do {
            store = LearnedStore(url: try LearnedStore.defaultURL())
        } catch {
            log.error("No Application Support folder; learned words will not be saved")
        }
        guard let shell = Shell(store: store) else {
            log.fault("Could not create the engine")
            return
        }
        if shell.start() {
            self.shell = shell
            return
        }
        // Permission was just granted but the tap is not allowed yet; retry.
        permissionTimer = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] timer in
            if shell.start() {
                timer.invalidate()
                self?.shell = shell
            }
        }
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
