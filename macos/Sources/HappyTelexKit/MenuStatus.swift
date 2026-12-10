import Foundation

/// What the menu bar shows (D51): whether the user turned Happy Telex off
/// from the menu, and whether another input source pauses it (issue #36).
/// Both dim the icon; the menu's first line says which one it is.
///
/// "Off" is not saved: Happy Telex is always on after it starts, so a
/// forgotten switch cannot look like a broken app after a restart, and
/// nothing new is written to disk (SPEC 6 rule 3).
public struct MenuStatus: Equatable {
    public var turnedOff: Bool
    public var input: InputSourceStatus

    public init(turnedOff: Bool = false, input: InputSourceStatus = .active) {
        self.turnedOff = turnedOff
        self.input = input
    }

    /// The icon is dimmed whenever Happy Telex is not typing.
    public var isDimmed: Bool { turnedOff || input.isPaused }

    /// Lines for the top of the menu. "Off" wins: switching input source
    /// would not help while the user has turned it off.
    public var menuLines: [String] {
        turnedOff ? ["\(AppIdentity.name) đang tắt"] : input.menuLines
    }

    public var toolTip: String {
        turnedOff ? "\(AppIdentity.name) — Đang tắt" : input.toolTip
    }

    /// The menu item that turns Happy Telex on and off; it shows a
    /// checkmark while on.
    public static let switchTitle = "Bật \(AppIdentity.name)"
}
