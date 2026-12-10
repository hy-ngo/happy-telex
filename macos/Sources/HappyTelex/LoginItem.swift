import AppKit
import ServiceManagement

/// Launch at login through `SMAppService.mainApp` (macOS 13 and later).
enum LoginItem {
    enum State {
        case on
        case off
        /// Turned on, but the user must allow it in Login Items settings.
        case needsApproval
        /// macOS 12: not available.
        case unavailable
    }

    static var state: State {
        guard #available(macOS 13, *) else { return .unavailable }
        switch SMAppService.mainApp.status {
        case .enabled: return .on
        case .requiresApproval: return .needsApproval
        default: return .off
        }
    }

    /// Turns it on or off. Throws what macOS reports (for example when the
    /// app is not in a folder macOS allows, or not signed).
    static func set(_ on: Bool) throws {
        guard #available(macOS 13, *) else { return }
        if on {
            try SMAppService.mainApp.register()
        } else {
            try SMAppService.mainApp.unregister()
        }
    }

    static func openSettings() {
        guard #available(macOS 13, *) else { return }
        SMAppService.openSystemSettingsLoginItems()
    }
}
