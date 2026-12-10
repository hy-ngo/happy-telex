import AppKit
import HappyTelexKit

/// The menu bar item and its menu (SPEC 7, issue P2-02). Vietnamese with
/// English in brackets. Contains only: Excluded apps, Learned words,
/// Launch at login, Quit. There is no Vietnamese/English switch (D1).
/// When another input source is selected, the icon dims and the menu starts
/// with a note saying Happy Telex is paused (issue #36).
///
/// Never shows anything typed: the learned words are the saved list, not
/// typing history.
final class MenuController: NSObject, NSMenuDelegate {
    private unowned let app: AppDelegate
    private let statusItem: NSStatusItem
    private let menu = NSMenu()
    /// Computes how a learned word looks in Vietnamese. Separate from the
    /// typing engine; main thread only.
    private let scratch = CoreEngine()
    private var inputStatus: InputSourceStatus = .active

    init(delegate: AppDelegate) {
        app = delegate
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        super.init()
        if let image = Bundle.main.image(forResource: "MenuBarIcon") {
            image.isTemplate = true
            image.size = NSSize(width: 18, height: 18)
            statusItem.button?.image = image
        } else {
            statusItem.button?.title = "HT"
        }
        statusItem.button?.toolTip = AppIdentity.name
        menu.delegate = self
        menu.autoenablesItems = false
        statusItem.menu = menu
    }

    /// Dims the icon (it stays a template image) while Happy Telex is
    /// paused by another input source; the menu lines follow on next open.
    func update(_ status: InputSourceStatus) {
        inputStatus = status
        statusItem.button?.appearsDisabled = status.isPaused
        statusItem.button?.toolTip = status.toolTip
    }

    // MARK: - NSMenuDelegate

    func menuNeedsUpdate(_ menu: NSMenu) {
        guard menu === self.menu else { return }
        rebuild()
    }

    func menuDidClose(_ menu: NSMenu) {
        guard menu === self.menu else { return }
        // Without permission nothing works; bring the explanation back.
        if !app.hasPermission {
            DispatchQueue.main.async { [weak self] in self?.app.showOnboarding() }
        }
    }

    // MARK: - Building

    private func rebuild() {
        menu.removeAllItems()

        let lines = inputStatus.menuLines
        if !lines.isEmpty {
            for line in lines { menu.addItem(note(line)) }
            menu.addItem(.separator())
        }

        let excludedItem = NSMenuItem(title: "Ứng dụng bỏ qua (Excluded apps)", action: nil, keyEquivalent: "")
        excludedItem.submenu = excludedMenu()
        menu.addItem(excludedItem)

        let learnedItem = NSMenuItem(title: "Từ đã học (Learned words)", action: nil, keyEquivalent: "")
        learnedItem.submenu = learnedMenu()
        menu.addItem(learnedItem)

        menu.addItem(.separator())
        menu.addItem(loginItem())
        menu.addItem(.separator())
        menu.addItem(item("Thoát Happy Telex (Quit)", #selector(quit), key: "q"))
    }

    private func excludedMenu() -> NSMenu {
        let sub = NSMenu()
        sub.autoenablesItems = false
        sub.addItem(note("Happy Telex không gõ tiếng Việt trong các ứng dụng này"))
        sub.addItem(note("(Happy Telex stays off in these apps)"))
        sub.addItem(.separator())

        // Installed apps by name; built-in entries that are not installed
        // are only counted, to keep the list short.
        var shown: [(name: String, id: String)] = []
        var notInstalled = 0
        for id in app.excluded.effective {
            if let name = Self.appName(for: id) {
                shown.append((name, id))
            } else if app.excluded.defaults.contains(id) {
                notInstalled += 1
            } else {
                shown.append((id, id))
            }
        }
        shown.sort { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }

        for entry in shown {
            let row = NSMenuItem(title: entry.name, action: nil, keyEquivalent: "")
            row.toolTip = entry.id
            let rowMenu = NSMenu()
            rowMenu.autoenablesItems = false
            rowMenu.addItem(note(entry.id))
            let remove = item("Bỏ khỏi danh sách (Remove)", #selector(removeExcluded(_:)))
            remove.representedObject = entry.id
            rowMenu.addItem(remove)
            row.submenu = rowMenu
            sub.addItem(row)
        }
        if notInstalled > 0 {
            sub.addItem(note("+ \(notInstalled) ứng dụng mặc định chưa cài (built-in, not installed)"))
        }
        if shown.isEmpty && notInstalled == 0 {
            sub.addItem(note("Danh sách trống (No apps)"))
        }

        sub.addItem(.separator())
        if let front = app.lastOtherApp, let id = front.bundleIdentifier, ExcludedAppsList.isValidID(id) {
            let name = front.localizedName ?? id
            if app.excluded.contains(id) {
                sub.addItem(note("“\(name)” đã có trong danh sách (already excluded)"))
            } else {
                let add = item("Thêm “\(name)” (Add this app)", #selector(addExcluded(_:)))
                add.representedObject = id
                add.toolTip = id
                sub.addItem(add)
            }
        } else {
            sub.addItem(note("Thêm ứng dụng đang dùng (Add the app in front)"))
        }
        return sub
    }

    private func learnedMenu() -> NSMenu {
        let sub = NSMenu()
        sub.autoenablesItems = false
        guard let words = app.learnedWords else {
            sub.addItem(note("Không có (Not available)"))
            return sub
        }
        if words.isEmpty {
            sub.addItem(note("Chưa có từ nào (No learned words yet)"))
            sub.addItem(note("Bấm Delete hai lần ngay sau một từ để dạy"))
            sub.addItem(note("(Press Delete right after a word, twice, to teach it)"))
            return sub
        }
        for w in words.sorted(by: { $0.word < $1.word }) {
            let row = NSMenuItem(title: title(for: w), action: nil, keyEquivalent: "")
            let rowMenu = NSMenu()
            rowMenu.autoenablesItems = false
            let remove = item("Quên từ này (Remove)", #selector(removeLearned(_:)))
            remove.representedObject = w.word
            rowMenu.addItem(remove)
            row.submenu = rowMenu
            sub.addItem(row)
        }
        sub.addItem(.separator())
        sub.addItem(item("Xoá tất cả… (Clear all)", #selector(clearLearned)))
        return sub
    }

    private func title(for w: LearnedWord) -> String {
        switch w.reading {
        case .vietnamese:
            let form = scratch.map { LearnedEditing.preferredForm(of: w, scratch: $0) } ?? w.word
            return "\(w.word) → \(form)  (tiếng Việt)"
        case .english:
            return "\(w.word) → \(w.word)  (tiếng Anh · English)"
        }
    }

    private func loginItem() -> NSMenuItem {
        let row = item("Mở khi đăng nhập (Launch at login)", #selector(toggleLogin))
        switch LoginItem.state {
        case .on:
            row.state = .on
        case .off:
            row.state = .off
        case .needsApproval:
            row.state = .mixed
            row.title = "Mở khi đăng nhập — cần cho phép (Launch at login — needs approval)"
        case .unavailable:
            row.isEnabled = false
            row.title = "Mở khi đăng nhập (cần macOS 13) (Launch at login, macOS 13+)"
        }
        return row
    }

    // MARK: - Actions

    @objc private func addExcluded(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String else { return }
        app.addExcluded(id)
    }

    @objc private func removeExcluded(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String else { return }
        app.removeExcluded(id)
    }

    @objc private func removeLearned(_ sender: NSMenuItem) {
        guard let word = sender.representedObject as? String else { return }
        app.removeLearned(word)
    }

    @objc private func clearLearned() {
        NSApp.activate(ignoringOtherApps: true)
        let alert = NSAlert()
        alert.messageText = "Xoá tất cả từ đã học? (Clear all learned words?)"
        alert.informativeText = "Happy Telex sẽ quay về cách đoán mặc định cho mọi từ. Không thể hoàn tác.\n(Every word goes back to its default. This cannot be undone.)"
        alert.addButton(withTitle: "Xoá tất cả (Clear all)")
        alert.addButton(withTitle: "Huỷ (Cancel)")
        alert.buttons.first?.hasDestructiveAction = true
        if alert.runModal() == .alertFirstButtonReturn {
            app.clearLearned()
        }
    }

    @objc private func toggleLogin() {
        switch LoginItem.state {
        case .needsApproval:
            LoginItem.openSettings()
            return
        case .unavailable:
            return
        case .on, .off:
            break
        }
        let turnOn = LoginItem.state == .off
        do {
            try LoginItem.set(turnOn)
            if LoginItem.state == .needsApproval { LoginItem.openSettings() }
        } catch {
            NSApp.activate(ignoringOtherApps: true)
            let alert = NSAlert()
            alert.messageText = "Không đổi được “Mở khi đăng nhập” (Could not change Launch at login)"
            alert.informativeText = "\(error.localizedDescription)\n\nHãy chép Happy Telex vào thư mục Ứng dụng (Applications) rồi thử lại.\n(Move Happy Telex to Applications and try again.)"
            alert.runModal()
        }
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }

    // MARK: - Helpers

    private func item(_ title: String, _ action: Selector, key: String = "") -> NSMenuItem {
        let i = NSMenuItem(title: title, action: action, keyEquivalent: key)
        i.target = self
        return i
    }

    private func note(_ title: String) -> NSMenuItem {
        let i = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        i.isEnabled = false
        return i
    }

    /// The app's name if it is installed, else nil.
    static func appName(for bundleID: String) -> String? {
        guard let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleID) else { return nil }
        let name = FileManager.default.displayName(atPath: url.path)
        return name.hasSuffix(".app") ? String(name.dropLast(4)) : name
    }
}
