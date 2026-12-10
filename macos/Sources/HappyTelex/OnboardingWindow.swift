import AppKit

/// First launch: explains the Accessibility permission, opens the right
/// System Settings pane, and shows when access has been granted. The app
/// starts working at that moment, with no restart (AppDelegate polls).
final class OnboardingWindowController: NSWindowController {
    private let openSettings: () -> Void
    private let status = NSTextField(labelWithString: "")
    private let spinner = NSProgressIndicator()
    private let button = NSButton()
    private var granted = false

    init(openSettings: @escaping () -> Void) {
        self.openSettings = openSettings
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 500, height: 500),
            styleMask: [.titled, .closable],
            backing: .buffered, defer: false
        )
        window.title = "Happy Telex"
        window.isReleasedWhenClosed = false
        super.init(window: window)
        build()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    func show() {
        NSApp.activate(ignoringOtherApps: true)
        window?.center()
        window?.makeKeyAndOrderFront(nil)
    }

    func update(granted: Bool) {
        self.granted = granted
        if granted {
            spinner.stopAnimation(nil)
            spinner.isHidden = true
            status.stringValue = "✓ Đã xong. Happy Telex đang hoạt động.\n(Done. Happy Telex is working.)"
            button.title = "Đóng (Close)"
        } else {
            spinner.isHidden = false
            spinner.startAnimation(nil)
            status.stringValue = "Đang chờ quyền Trợ năng…\n(Waiting for Accessibility access)"
            button.title = "Mở Cài đặt Hệ thống (Open System Settings)"
        }
    }

    private func build() {
        guard let content = window?.contentView else { return }

        let icon = NSImageView()
        icon.image = NSApp.applicationIconImage
        icon.imageScaling = .scaleProportionallyUpOrDown

        let title = NSTextField(labelWithString: "Chào mừng đến với Happy Telex")
        title.font = .boldSystemFont(ofSize: 17)

        let body = NSTextField(wrappingLabelWithString: """
            Happy Telex cần quyền Trợ năng (Accessibility) để đọc các phím bạn gõ \
            và gõ lại chữ tiếng Việt cho bạn.

            1. Bấm nút bên dưới để mở Cài đặt Hệ thống › Quyền riêng tư & Bảo mật › Trợ năng.
            2. Bật Happy Telex trong danh sách.

            Happy Telex hoạt động ngay, không cần mở lại.

            Hãy dùng bàn phím ABC (hoặc US). Nếu đang bật một bộ gõ tiếng Việt khác, \
            kể cả bộ gõ Tiếng Việt có sẵn của Apple, hãy chuyển sang ABC: khi đó \
            Happy Telex tạm dừng và biểu tượng trên thanh menu mờ đi.

            Không chữ nào bạn gõ được lưu lại hay gửi đi. Happy Telex chỉ lưu, trên máy này, \
            danh sách từ đã học và danh sách ứng dụng bỏ qua.
            """)
        body.font = .systemFont(ofSize: 13)

        let english = NSTextField(wrappingLabelWithString: """
            Happy Telex needs Accessibility access to read your keys and type Vietnamese. \
            Turn it on in System Settings › Privacy & Security › Accessibility. \
            Use the ABC (or US) keyboard: under any other input source, including \
            Apple's own Vietnamese, Happy Telex pauses and its menu bar icon dims. \
            Nothing you type is stored or sent.
            """)
        english.font = .systemFont(ofSize: 11)
        english.textColor = .secondaryLabelColor

        spinner.style = .spinning
        spinner.controlSize = .small

        status.font = .systemFont(ofSize: 12)
        status.textColor = .secondaryLabelColor
        status.maximumNumberOfLines = 2

        button.bezelStyle = .rounded
        button.keyEquivalent = "\r"
        button.target = self
        button.action = #selector(buttonPressed)

        let statusRow = NSStackView(views: [spinner, status])
        statusRow.orientation = .horizontal
        statusRow.spacing = 8

        let stack = NSStackView(views: [icon, title, body, english, statusRow, button])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 12
        stack.setCustomSpacing(16, after: english)
        stack.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(stack)

        NSLayoutConstraint.activate([
            icon.widthAnchor.constraint(equalToConstant: 56),
            icon.heightAnchor.constraint(equalToConstant: 56),
            stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 28),
            stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -28),
            stack.topAnchor.constraint(equalTo: content.topAnchor, constant: 24),
            stack.bottomAnchor.constraint(lessThanOrEqualTo: content.bottomAnchor, constant: -24),
            body.widthAnchor.constraint(equalTo: stack.widthAnchor),
            english.widthAnchor.constraint(equalTo: stack.widthAnchor),
        ])
        update(granted: false)
    }

    @objc private func buttonPressed() {
        if granted {
            close()
        } else {
            openSettings()
        }
    }
}
