import AppKit
import ApplicationServices
import Carbon
import HappyTelexKit
import os

/// The event tap: feeds key-downs to the core and applies its actions,
/// following SPEC section 6. Everything runs on the main thread, so one
/// engine is only ever used from one thread (D33).
///
/// Nothing typed is logged, stored or sent. Log lines carry state only.
final class Shell {
    /// Written into `eventSourceUserData` of every event we post, so the tap
    /// lets its own events through untouched.
    static let marker: Int64 = 0x4854_454C_4558 // "HTELEX"

    private let log = Logger(subsystem: AppIdentity.bundleID, category: "shell")
    private let engine: CoreEngine
    private var mirror = WordMirror()
    private let store: LearnedStore?
    private let saveQueue = DispatchQueue(label: AppIdentity.bundleID + ".save")
    private let eventSource = CGEventSource(stateID: .privateState)

    private var tap: CFMachPort?
    private var tapSource: CFRunLoopSource?
    private var watchdog: Timer?

    // Cached system state (SPEC 6, rules 4 and 5), refreshed by notifications.
    private var frontBundleID: String?
    private var frontPID: pid_t?
    /// The excluded apps in effect (built-in plus the user's changes, D37).
    /// Set from the menu; a plain set so the typing path only does a lookup.
    var excludedIDs: Set<String> = ExcludedApps.defaults
    /// Turned off from the menu (D51): every key passes untouched. Turning
    /// it off or on forgets the current word.
    var turnedOff = false {
        didSet { resetWord() }
    }
    private var latinLayout = true
    private var focusObserver: AXObserver?
    /// The element Accessibility last reported as focused (D39).
    private var focusTracker = FocusTracker()

    /// The previous boundary key event, kept so a toggle can retype Enter or
    /// Tab with the same key and modifiers (Shift+Return stays Shift+Return).
    private var lastBoundaryEvent: CGEvent?
    /// True right after an Enter or Tab boundary until the next event: the
    /// next Delete must pass the focus check first (FocusGuard, D36).
    private var deleteNeedsFocusCheck = false
    /// The element focused when that Enter or Tab arrived.
    private var focusAtBoundary: AnyHashable?

    /// Text buffer for keyboardGetUnicodeString, allocated once.
    private var charBuffer = [UniChar](repeating: 0, count: 8)

    init?(store: LearnedStore?) {
        guard let engine = CoreEngine() else { return nil }
        self.engine = engine
        self.store = store
        if let store {
            let words = store.load()
            let kept = engine.loadLearned(words)
            log.info("Loaded learned words: \(kept, privacy: .public) of \(words.count, privacy: .public)")
        }
    }

    // MARK: - Start

    /// Creates the event tap. Fails without Accessibility permission.
    func start() -> Bool {
        if tap != nil { return true }
        let mask: CGEventMask =
            (1 << CGEventType.keyDown.rawValue)
            | (1 << CGEventType.leftMouseDown.rawValue)
            | (1 << CGEventType.rightMouseDown.rawValue)
            | (1 << CGEventType.otherMouseDown.rawValue)
        let refcon = Unmanaged.passUnretained(self).toOpaque()
        guard let tap = CGEvent.tapCreate(
            tap: .cgSessionEventTap,
            place: .headInsertEventTap,
            options: .defaultTap,
            eventsOfInterest: mask,
            callback: { proxy, type, event, refcon in
                guard let refcon else { return Unmanaged.passUnretained(event) }
                let shell = Unmanaged<Shell>.fromOpaque(refcon).takeUnretainedValue()
                return shell.handle(proxy: proxy, type: type, event: event)
            },
            userInfo: refcon
        ) else {
            log.error("Could not create the event tap")
            return false
        }
        self.tap = tap
        let src = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0)
        tapSource = src
        CFRunLoopAddSource(CFRunLoopGetMain(), src, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)

        // Accessibility calls made from the tap must never stall typing.
        AXUIElementSetMessagingTimeout(AXUIElementCreateSystemWide(), 0.1)

        observeSystem()
        // Rule 6: macOS disables a tap that is slow or after some input;
        // the callback re-enables it, and this timer catches anything else.
        watchdog = Timer.scheduledTimer(withTimeInterval: 3, repeats: true) { [weak self] _ in
            self?.checkTap()
        }
        log.info("Event tap started")
        return true
    }

    private func checkTap() {
        guard let tap, !CGEvent.tapIsEnabled(tap: tap) else { return }
        log.notice("Event tap was disabled; re-enabling")
        CGEvent.tapEnable(tap: tap, enable: true)
        resetWord()
    }

    // MARK: - System state

    private func observeSystem() {
        let ws = NSWorkspace.shared
        frontBundleID = ws.frontmostApplication?.bundleIdentifier
        frontPID = ws.frontmostApplication?.processIdentifier
        watchFocus(of: ws.frontmostApplication)
        ws.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
        ) { [weak self] note in
            let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            self?.frontBundleID = app?.bundleIdentifier
            self?.frontPID = app?.processIdentifier
            self?.watchFocus(of: app)
            self?.resetWord() // Rule 1: app switch.
        }

        latinLayout = SystemState.latinLayoutActive()
        DistributedNotificationCenter.default().addObserver(
            forName: NSNotification.Name(kTISNotifySelectedKeyboardInputSourceChanged as String),
            object: nil, queue: .main
        ) { [weak self] _ in
            self?.latinLayout = SystemState.latinLayoutActive()
            self?.resetWord()
        }
    }

    /// Rule 1: focus change inside the front app. Many apps report it
    /// through Accessibility; browsers and Electron apps often do not, which
    /// is why the Delete toggle after Enter/Tab has its own check. Those apps
    /// also repeat the report for the field that already has focus, so only
    /// a report naming a different element resets the word (D39).
    private func watchFocus(of app: NSRunningApplication?) {
        if let old = focusObserver {
            CFRunLoopRemoveSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(old), .commonModes)
            focusObserver = nil
        }
        focusTracker.forget()
        guard let pid = app?.processIdentifier else { return }
        var observer: AXObserver?
        let callback: AXObserverCallback = { _, element, _, refcon in
            guard let refcon else { return }
            Unmanaged<Shell>.fromOpaque(refcon).takeUnretainedValue().focusReported(element)
        }
        guard AXObserverCreate(pid, callback, &observer) == .success, let observer else { return }
        let appElement = AXUIElementCreateApplication(pid)
        let refcon = Unmanaged.passUnretained(self).toOpaque()
        guard AXObserverAddNotification(
            observer, appElement, kAXFocusedUIElementChangedNotification as CFString, refcon
        ) == .success else { return }
        CFRunLoopAddSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(observer), .commonModes)
        focusObserver = observer
    }

    /// Rule 1, D39: Chromium and Electron apps report the field that already
    /// has focus again while the user types; only a different element is a
    /// focus change.
    private func focusReported(_ element: AXUIElement) {
        if focusTracker.report(AnyHashable(element)) {
            resetWord()
        }
    }

    /// Rules 3, 4 and 5, and the on/off switch (D51): when true, every key
    /// passes untouched.
    private var passive: Bool {
        if turnedOff { return true }
        if !latinLayout { return true }
        if let id = frontBundleID, excludedIDs.contains(id) { return true }
        return SystemState.secureInputOn()
    }

    func resetWord() {
        engine.reset()
        mirror.reset()
        deleteNeedsFocusCheck = false
        focusAtBoundary = nil
    }

    // MARK: - Events

    private func handle(proxy: CGEventTapProxy, type: CGEventType, event: CGEvent) -> Unmanaged<CGEvent>? {
        switch type {
        case .tapDisabledByTimeout, .tapDisabledByUserInput:
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
            resetWord()
            return Unmanaged.passUnretained(event)
        case .leftMouseDown, .rightMouseDown, .otherMouseDown:
            resetWord() // Rule 1: click.
            return Unmanaged.passUnretained(event)
        case .keyDown:
            break
        default:
            return Unmanaged.passUnretained(event)
        }
        if event.getIntegerValueField(.eventSourceUserData) == Self.marker {
            return Unmanaged.passUnretained(event)
        }
        if passive {
            resetWord()
            return Unmanaged.passUnretained(event)
        }

        let keyCode = UInt16(truncatingIfNeeded: event.getIntegerValueField(.keyboardEventKeycode))
        let input = KeyMap.classify(keyCode: keyCode, modifiers: modifiers(of: event), text: typedText(of: event))
        let checkFocus = deleteNeedsFocusCheck
        let focusBefore = focusAtBoundary
        deleteNeedsFocusCheck = false
        focusAtBoundary = nil

        switch input {
        case .reset:
            resetWord()
            return Unmanaged.passUnretained(event)

        case let .key(s):
            let action = engine.feedKey(s)
            mirror.apply(action, typed: s)
            return perform(action, proxy: proxy, event: event)

        case let .boundary(s):
            let action = engine.feedBoundary(s)
            mirror.applyBoundary(action, boundary: s)
            lastBoundaryEvent = event.copy()
            if s == "\n" || s == "\t" {
                // D36: remember which field had focus before the key moves
                // it. One Accessibility call, Enter and Tab only.
                deleteNeedsFocusCheck = true
                focusAtBoundary = SystemState.focusedElement().map { AnyHashable($0) }
            }
            return perform(action, proxy: proxy, event: event)

        case let .boundaryThenReset(s):
            let action = engine.feedBoundary(s)
            let result = perform(action, proxy: proxy, event: event)
            resetWord()
            return result

        case .delete:
            let expected = mirror.lastWordAndBoundary
            if checkFocus {
                // D36: after Enter or Tab, toggle only when sure.
                let tail = expected.map { $0.utf16.count } ?? 0
                let snapshot = tail > 0 ? SystemState.focusSnapshot(tailLength: tail) : nil
                if !FocusGuard.toggleAllowed(before: focusBefore, after: snapshot, expected: expected) {
                    resetWord()
                }
            } else if let expected {
                // D40: right after any other boundary or a toggle, check the
                // text before the caret (macOS autocorrect may have changed
                // it); no answer means toggle as before.
                let snapshot = SystemState.focusSnapshot(tailLength: expected.utf16.count)
                if !FocusGuard.toggleAllowedAfterBoundary(snapshot: snapshot, expected: expected) {
                    resetWord()
                }
            }
            let action = engine.feedDelete()
            mirror.apply(action, typed: nil)
            return perform(action, proxy: proxy, event: event)
        }
    }

    private func modifiers(of event: CGEvent) -> Modifiers {
        let f = event.flags
        var m: Modifiers = []
        if f.contains(.maskShift) { m.insert(.shift) }
        if f.contains(.maskControl) { m.insert(.control) }
        if f.contains(.maskAlternate) { m.insert(.option) }
        if f.contains(.maskCommand) { m.insert(.command) }
        return m
    }

    private func typedText(of event: CGEvent) -> String {
        var len = 0
        let cap = charBuffer.count
        return charBuffer.withUnsafeMutableBufferPointer { buf -> String in
            event.keyboardGetUnicodeString(maxStringLength: cap, actualStringLength: &len, unicodeString: buf.baseAddress)
            return String(utf16CodeUnits: buf.baseAddress!, count: min(len, cap))
        }
    }

    // MARK: - Applying actions

    /// SPEC 6, rule 2. For a correction the user's key is swallowed and
    /// everything is posted with `tapPostEvent` in this order: backspaces,
    /// the new text, then a copy of the user's key. Events posted through
    /// the tap proxy enter the session event stream right after this tap,
    /// one after another, in the order posted, so the app receives the
    /// correction before the boundary key (Enter included).
    private func perform(_ action: EngineAction, proxy: CGEventTapProxy, event: CGEvent) -> Unmanaged<CGEvent>? {
        saveLearnedIfChanged()
        // D52: in a browser, a selected autocomplete suggestion would eat the
        // first Delete of a correction. One Accessibility call, browsers and
        // deleting corrections only.
        var clearSelection = false
        if action.kind != .passThrough, action.backspaces > 0,
           let id = frontBundleID, AutocompleteGuard.browsers.contains(id), let pid = frontPID {
            clearSelection = SystemState.suggestionSelected(pid: pid)
        }
        let steps = Injection.plan(action, clearSelectionFirst: clearSelection)
        if steps.isEmpty { return Unmanaged.passUnretained(event) }
        // D39: never the key code of a letter key the user is holding.
        let textCode = InjectedKey.code { CGEventSource.keyState(.hidSystemState, key: CGKeyCode($0)) }
        for step in steps {
            switch step {
            case .backspace:
                postKey(code: KeyCode.delete, text: nil, proxy: proxy)
            case let .text(s):
                for ch in s {
                    postKey(code: textCode, text: String(ch), proxy: proxy)
                }
            case let .lastBoundaryKey(s):
                if let copy = lastBoundaryEvent?.copy() {
                    post(copy, proxy: proxy)
                    if let up = lastBoundaryEvent?.copy() {
                        up.type = .keyUp
                        post(up, proxy: proxy)
                    }
                } else {
                    postKey(code: s == "\n" ? KeyCode.returnKey : KeyCode.tab, text: nil, proxy: proxy)
                }
            case .originalKey:
                // The user's own key-up follows on its own.
                if let copy = event.copy() { post(copy, proxy: proxy) }
            }
        }
        return nil
    }

    private func postKey(code: UInt16, text: String?, proxy: CGEventTapProxy) {
        for down in [true, false] {
            guard let e = CGEvent(keyboardEventSource: eventSource, virtualKey: code, keyDown: down) else { continue }
            e.flags = []
            if let text {
                let units = Array(text.utf16)
                e.keyboardSetUnicodeString(stringLength: units.count, unicodeString: units)
            }
            post(e, proxy: proxy)
        }
    }

    private func post(_ e: CGEvent, proxy: CGEventTapProxy) {
        e.setIntegerValueField(.eventSourceUserData, value: Self.marker)
        e.tapPostEvent(proxy)
    }

    // MARK: - Learned words

    /// The learned list, for the menu.
    func learnedWords() -> [LearnedWord] {
        engine.learnedList()
    }

    /// Menu: forget one learned word. Goes through the engine (D32) and
    /// saves what the engine kept. Main thread, like the tap (D33).
    func removeLearned(_ word: String) {
        dispatchPrecondition(condition: .onQueue(.main))
        resetWord()
        save(LearnedEditing.remove(word, in: engine))
    }

    /// Menu: forget all learned words.
    func clearLearned() {
        dispatchPrecondition(condition: .onQueue(.main))
        resetWord()
        save(LearnedEditing.clear(in: engine))
    }

    /// The core reports a changed list once; save it off the typing path.
    private func saveLearnedIfChanged() {
        guard let list = engine.takeLearnedChange() else { return }
        save(list)
    }

    /// Saves on one serial queue, so saves land in the order they were made.
    private func save(_ list: [LearnedWord]) {
        guard let store else { return }
        let log = self.log
        saveQueue.async {
            do {
                try store.save(list)
            } catch {
                log.error("Could not save learned words")
            }
        }
    }
}
