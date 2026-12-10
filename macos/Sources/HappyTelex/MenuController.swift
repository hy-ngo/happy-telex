import AppKit
import HappyTelexKit

/// The menu bar item and its menu (SPEC 7, issue P2-02). Vietnamese with
/// English in brackets. Contains only: the on/off switch (D51),
/// Excluded apps, Learned words, Launch at login, User guide, Quit, and the
/// version line (D47). There is no Vietnamese/English switch (D1).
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
    private var status = MenuStatus()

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
    /// turned off or paused by another input source; the menu lines follow
    /// on next open.
    func update(_ status: MenuStatus) {
        self.status = status
        statusItem.button?.appearsDisabled = status.isDimmed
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

        let lines = status.menuLines
        if !lines.isEmpty {
            for line in lines { menu.addItem(note(line)) }
            menu.addItem(.separator())
        }

        let onOff = item(MenuStatus.switchTitle, #selector(toggleOnOff))
        onOff.state = status.turnedOff ? .off : .on
        menu.addItem(onOff)
        menu.addItem(.separator())

        let excludedItem = NSMenuItem(title: "Ứng dụng bỏ qua", action: nil, keyEquivalent: "")
        excludedItem.submenu = excludedMenu()
        menu.addItem(excludedItem)

        let learnedItem = NSMenuItem(title: "Từ đã học", action: nil, keyEquivalent: "")
        learnedItem.submenu = learnedMenu()
        menu.addItem(learnedItem)

        menu.addItem(.separator())
        menu.addItem(loginItem())
        menu.addItem(item("Hướng dẫn sử dụng", #selector(openGuide)))
        menu.addItem(.separator())
        menu.addItem(item("Thoát", #selector(quit), key: "q"))
        menu.addItem(.separator())
        menu.addItem(note(AppIdentity.versionLine(info: Bundle.main.infoDictionary)))
    }

    private func excludedMenu() -> NSMenu {
        let sub = NSMenu()
        sub.autoenablesItems = false
        sub.addItem(note("\(AppIdentity.name) không gõ tiếng Việt trong các ứng dụng này"))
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
            let rowMenu = NSMenu()
            rowMenu.autoenablesItems = false
            rowMenu.addItem(note(entry.id))
            let remove = item("Bỏ khỏi danh sách", #selector(removeExcluded(_:)))
            remove.representedObject = entry.id
            rowMenu.addItem(remove)
            row.submenu = rowMenu
            sub.addItem(row)
        }
        if notInstalled > 0 {
            sub.addItem(note("+ \(notInstalled) ứng dụng mặc định chưa cài"))
        }
        if shown.isEmpty && notInstalled == 0 {
            sub.addItem(note("Danh sách trống"))
        }

        sub.addItem(.separator())
        if let front = app.lastOtherApp, let id = front.bundleIdentifier, ExcludedAppsList.isValidID(id) {
            let name = front.localizedName ?? id
            if app.excluded.contains(id) {
                sub.addItem(note("“\(name)” đã có trong danh sách"))
            } else {
                let add = item("Thêm “\(name)”", #selector(addExcluded(_:)))
                add.representedObject = id
                add.toolTip = id
                sub.addItem(add)
            }
        } else {
            sub.addItem(note("Thêm ứng dụng đang dùng"))
        }
        return sub
    }

    private func learnedMenu() -> NSMenu {
        let sub = NSMenu()
        sub.autoenablesItems = false
        guard let words = app.learnedWords else {
            sub.addItem(note("Không tồn tại"))
            return sub
        }
        if words.isEmpty {
            sub.addItem(note("Chưa có từ nào"))
            sub.addItem(note("Bấm Space và Delete ngay sau từ vừa gõ để thay đổi cách viết từ đó."))
            sub.addItem(note("Đổi cùng một từ như vậy hai lần, từ đó sẽ được ghi nhớ."))
            return sub
        }
        for w in words.sorted(by: { $0.word < $1.word }) {
            let row = NSMenuItem(title: title(for: w), action: nil, keyEquivalent: "")
            let rowMenu = NSMenu()
            rowMenu.autoenablesItems = false
            let remove = item("Quên từ này", #selector(removeLearned(_:)))
            remove.representedObject = w.word
            rowMenu.addItem(remove)
            row.submenu = rowMenu
            sub.addItem(row)
        }
        sub.addItem(.separator())
        sub.addItem(item("Xóa tất cả", #selector(clearLearned)))
        return sub
    }

    private func title(for w: LearnedWord) -> String {
        switch w.reading {
        case .vietnamese:
            let form = scratch.map { LearnedEditing.preferredForm(of: w, scratch: $0) } ?? w.word
            return "\(w.word) → \(form)"
        case .english:
            return "\(w.word) → \(w.word)"
        }
    }

    private func loginItem() -> NSMenuItem {
        let row = item("Mở khi đăng nhập", #selector(toggleLogin))
        switch LoginItem.state {
        case .on:
            row.state = .on
        case .off:
            row.state = .off
        case .needsApproval:
            row.state = .mixed
            row.title = "Cần cho phép mở khi đăng nhập"
        case .unavailable:
            row.isEnabled = false
            row.title = "Mở khi đăng nhập (cần macOS 13)"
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
        alert.messageText = "Xóa tất cả từ đã học?"
        alert.informativeText = "Trả về mặc định. Tác vụ này không thể hoàn lại."
        alert.addButton(withTitle: "Xóa tất cả")
        alert.addButton(withTitle: "Hủy")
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
            alert.messageText = "“Mở khi đăng nhập” không thay đổi được"
            alert.informativeText = "\(error.localizedDescription)\n\nChép \(AppIdentity.name) vào thư mục Ứng dụng rồi thử lại."
            alert.runModal()
        }
    }

    @objc private func toggleOnOff() {
        app.setTurnedOff(!status.turnedOff)
    }

    @objc private func openGuide() {
        NSWorkspace.shared.open(AppIdentity.guideURL)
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
