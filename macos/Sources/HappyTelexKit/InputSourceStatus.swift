import Foundation

/// Whether Happy Telex can type with the current input source (SPEC 6,
/// rule 5), and what the menu bar shows about it (issue #36).
///
/// Happy Telex works only on a plain Latin keyboard layout (ABC, US).
/// Under any input method it stays passive and lets every key through; that
/// includes Apple's own Vietnamese input methods, which do their own Telex
/// without English restore. Being passive is by design, so it must be
/// visible: the icon dims and the menu says why.
public enum InputSourceStatus: Equatable {
    /// A Latin keyboard layout: Happy Telex is typing.
    case active
    /// Another input method or a non-Latin layout is selected: Happy Telex
    /// is paused. `name` is the input source's name as macOS shows it
    /// (for example "Simple Telex"), when known.
    case pausedOtherInputSource(name: String?)

    /// The value of `kTISTypeKeyboardLayout`.
    public static let keyboardLayoutType = "TISTypeKeyboardLayout"

    /// Decides from the current input source's properties
    /// (`kTISPropertyInputSourceType`, `kTISPropertyInputSourceIsASCIICapable`,
    /// `kTISPropertyLocalizedName`). The same rule the typing path uses.
    public init(type: String?, asciiCapable: Bool, name: String?) {
        if type == Self.keyboardLayoutType && asciiCapable {
            self = .active
        } else {
            let trimmed = name?.trimmingCharacters(in: .whitespacesAndNewlines)
            self = .pausedOtherInputSource(name: (trimmed?.isEmpty ?? true) ? nil : trimmed)
        }
    }

    public var isPaused: Bool { self != .active }

    /// Lines for the top of the menu, or empty when active. Vietnamese with
    /// English in brackets, like the rest of the menu.
    public var menuLines: [String] {
        switch self {
        case .active:
            return []
        case let .pausedOtherInputSource(name):
            var lines = ["Tạm dừng: đang dùng bộ gõ khác (Paused: another input source is on)"]
            if let name {
                lines.append("Bộ gõ đang chọn: \(name) (Current input source)")
            }
            lines.append("Chuyển sang bàn phím ABC để gõ với Happy Telex (Switch to ABC)")
            return lines
        }
    }

    /// Tooltip for the menu bar icon.
    public var toolTip: String {
        switch self {
        case .active:
            return "Happy Telex"
        case .pausedOtherInputSource:
            return "Happy Telex — Tạm dừng: đang dùng bộ gõ khác (Paused: another input source is on)"
        }
    }
}
