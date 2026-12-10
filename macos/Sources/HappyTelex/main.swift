import AppKit

// Menu bar app with no Dock icon (LSUIElement in Info.plist; `.accessory`
// here too, for `swift run`).
let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
