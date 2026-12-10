import AppKit
import ApplicationServices
import Carbon
import HappyTelexKit
import os

/// Starts the pieces: the shell (event tap), the menu bar item, and the
/// onboarding window while Accessibility permission is missing.
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let log = Logger(subsystem: AppIdentity.bundleID, category: "app")
    private var shell: Shell?
    private var menu: MenuController?
    private var onboarding: OnboardingWindowController?
    private var permissionTimer: Timer?
    private var startRetryTimer: Timer?
    private var running = false
    /// Turned off from the menu (D51). Not saved: on at every start.
    private var turnedOff = false

    private var excludedStore: ExcludedAppsStore?
    private(set) var excluded = ExcludedAppsList()

    /// The app the user was in before opening the menu. While the menu is
    /// open the front app can be Happy Telex itself, so it is tracked here,
    /// skipping our own activations.
    private(set) var lastOtherApp: NSRunningApplication?

    func applicationDidFinishLaunching(_ notification: Notification) {
        loadExcluded()
        trackFrontApp()

        var learnedStore: LearnedStore?
        do {
            learnedStore = LearnedStore(url: try LearnedStore.defaultURL())
        } catch {
            log.error("No Application Support folder; learned words will not be saved")
        }
        // The engine is created now so the menu can show and edit learned
        // words even before permission; the tap starts once it is granted.
        shell = Shell(store: learnedStore)
        if shell == nil { log.fault("Could not create the engine") }
        shell?.excludedIDs = excluded.effective

        menu = MenuController(delegate: self)
        watchInputSource()

        if AXIsProcessTrusted() {
            startShell()
        } else {
            showOnboarding()
        }
    }

    // MARK: - Permission and start

    var hasPermission: Bool { AXIsProcessTrusted() }
    var isRunning: Bool { running }

    func showOnboarding() {
        if onboarding == nil {
            onboarding = OnboardingWindowController { [weak self] in self?.askSystemForPermission() }
        }
        onboarding?.update(granted: running)
        onboarding?.show()
        waitForPermission()
    }

    /// Adds Happy Telex to the Accessibility list (the system prompt) and
    /// opens Privacy & Security > Accessibility.
    private func askSystemForPermission() {
        let options = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
        waitForPermission()
    }

    /// Checks every second; starts the shell as soon as access is granted,
    /// with no restart.
    private func waitForPermission() {
        guard permissionTimer == nil, !running else { return }
        permissionTimer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            guard let self, AXIsProcessTrusted() else { return }
            self.permissionTimer?.invalidate()
            self.permissionTimer = nil
            self.startShell()
        }
    }

    private func startShell() {
        guard let shell, !running else { return }
        if shell.start() {
            didStart()
            return
        }
        // Permission was just granted but the tap is not allowed yet; retry.
        startRetryTimer?.invalidate()
        startRetryTimer = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] timer in
            guard let self else { timer.invalidate(); return }
            if shell.start() {
                timer.invalidate()
                self.startRetryTimer = nil
                self.didStart()
            }
        }
    }

    private func didStart() {
        running = true
        log.info("Happy Telex is running")
        onboarding?.update(granted: true)
    }

    // MARK: - Input source (SPEC 6 rule 5, issue #36)

    /// Shows in the menu bar when Happy Telex is paused because another
    /// input source (for example Apple's Vietnamese) is selected. The shell
    /// keeps its own copy of the same check for the typing path.
    private func watchInputSource() {
        refreshInputSource()
        DistributedNotificationCenter.default().addObserver(
            forName: NSNotification.Name(kTISNotifySelectedKeyboardInputSourceChanged as String),
            object: nil, queue: .main
        ) { [weak self] _ in
            self?.refreshInputSource()
        }
    }

    private func refreshInputSource() {
        menu?.update(MenuStatus(turnedOff: turnedOff, input: SystemState.inputSourceStatus()))
    }

    // MARK: - On/off (D51)

    func setTurnedOff(_ off: Bool) {
        turnedOff = off
        shell?.turnedOff = off
        refreshInputSource()
    }

    // MARK: - Front app

    private func trackFrontApp() {
        let ws = NSWorkspace.shared
        if let front = ws.frontmostApplication, !isSelf(front) { lastOtherApp = front }
        ws.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
        ) { [weak self] note in
            guard let self,
                  let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication,
                  !self.isSelf(app)
            else { return }
            self.lastOtherApp = app
        }
    }

    private func isSelf(_ app: NSRunningApplication) -> Bool {
        app.processIdentifier == ProcessInfo.processInfo.processIdentifier
            || app.bundleIdentifier == AppIdentity.bundleID
    }

    // MARK: - Excluded apps (D37)

    private func loadExcluded() {
        do {
            let store = ExcludedAppsStore(url: try ExcludedAppsStore.defaultURL())
            excludedStore = store
            excluded = store.load()
        } catch {
            log.error("No Application Support folder; excluded apps will not be saved")
        }
    }

    func addExcluded(_ id: String) {
        var list = excluded
        guard list.add(id) else { return }
        applyExcluded(list)
    }

    func removeExcluded(_ id: String) {
        var list = excluded
        list.remove(id)
        applyExcluded(list)
    }

    private func applyExcluded(_ list: ExcludedAppsList) {
        excluded = list
        shell?.excludedIDs = list.effective
        do {
            try excludedStore?.save(list)
        } catch {
            log.error("Could not save excluded apps")
        }
    }

    // MARK: - Learned words

    var learnedWords: [LearnedWord]? { shell?.learnedWords() }

    func removeLearned(_ word: String) { shell?.removeLearned(word) }

    func clearLearned() { shell?.clearLearned() }
}
