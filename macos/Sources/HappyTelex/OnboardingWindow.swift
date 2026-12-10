import AppKit
import HappyTelexKit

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
        window.title = AppIdentity.name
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
            status.stringValue = "✓ Đã xong. \(AppIdentity.name) đang hoạt động."
            button.title = "Đóng"
        } else {
            spinner.isHidden = false
            spinner.startAnimation(nil)
            status.stringValue = "Đang chờ quyền Trợ năng…"
            button.title = "Mở Cài Đặt Hệ Thống"
        }
    }

    private func build() {
        guard let content = window?.contentView else { return }

        let icon = NSImageView()
        icon.image = NSApp.applicationIconImage
        icon.imageScaling = .scaleProportionallyUpOrDown

        let title = NSTextField(labelWithString: "Gõ tiếng Việt và tiếng Anh cùng Telex")
        title.font = .boldSystemFont(ofSize: 17)

        let body = NSTextField(wrappingLabelWithString: """
            \(AppIdentity.name) cần quyền Trợ năng (Accessibility) để đọc các phím bạn gõ \
            và gõ lại chữ tiếng Việt hoặc tiếng Anh cho bạn.

            1. Bấm nút bên dưới để mở Cài đặt Hệ thống › Quyền riêng tư & Bảo mật › Trợ năng.
            2. Bật \(AppIdentity.name) trong danh sách.

            Ứng dụng hoạt động ngay sau khi được cho phép, không cần khởi động lại.

            Hãy dùng bàn phím ABC (hoặc US). Biểu tượng \(AppIdentity.name) trên thanh menu \
            mờ đi và bị vô hiệu hóa khi có bộ gõ tiếng Việt khác đang bật, kể cả bộ gõ \
            mặc định Telex của Apple.

            Không chữ nào bạn gõ được lưu lại hay gửi đi. \(AppIdentity.name) chỉ lưu trên máy này \
            danh sách từ đã học và các ứng dụng bỏ qua.
            """)
        body.font = .systemFont(ofSize: 13)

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

        let stack = NSStackView(views: [icon, title, body, statusRow, button])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 12
        stack.setCustomSpacing(16, after: body)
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
