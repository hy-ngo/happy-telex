// Read-only probe: what does Accessibility report for the focused text field?
// Used to check whether Chrome's address bar reports its highlighted
// autocomplete suggestion as a selection (COMPATIBILITY.md, address bar).
//
// Prints lengths, positions and error codes only, never the text itself.
// Run:  swift scripts/probe-focus.swift [--enable-chrome-ax]
// The terminal app running it needs Accessibility permission.
//
// --enable-chrome-ax sets Chrome's AXManualAccessibility attribute, which asks
// Chrome to build its accessibility tree (what screen readers do). It lasts
// until Chrome quits and may make Chrome slightly slower meanwhile.

import AppKit
import ApplicationServices
import Foundation

guard AXIsProcessTrusted() else {
    print("This terminal has no Accessibility permission (System Settings > Privacy & Security > Accessibility).")
    exit(1)
}

let enableChromeAX = CommandLine.arguments.contains("--enable-chrome-ax")

func copy(_ el: AXUIElement, _ name: String) -> (CFTypeRef?, AXError) {
    var v: CFTypeRef?
    let err = AXUIElementCopyAttributeValue(el, name as CFString, &v)
    return (err == .success ? v : nil, err)
}

func describe(_ el: AXUIElement) -> String {
    let role = copy(el, kAXRoleAttribute).0 as? String ?? "?"
    var sel = "no selection range"
    let (r, rErr) = copy(el, kAXSelectedTextRangeAttribute)
    if let r {
        var range = CFRange()
        if AXValueGetValue(r as! AXValue, .cfRange, &range) {
            sel = "caret at \(range.location), selected length \(range.length)"
        }
    } else {
        sel = "no selection range (error \(rErr.rawValue))"
    }
    let len = (copy(el, kAXValueAttribute).0 as? String)?.utf16.count ?? -1
    let (n, nErr) = copy(el, kAXNumberOfCharactersAttribute)
    let count = (n as? Int).map(String.init) ?? "error \(nErr.rawValue)"
    return "role \(role), \(sel), field length \(len), number of characters \(count)"
}

print("Click in Chrome's address bar and type, e.g. `ho`, so a highlighted suggestion shows.")
print("Reading Chrome's focused field every second for 30 seconds (Chrome need not be in front)...")

let system = AXUIElementCreateSystemWide()
var enabled = Set<pid_t>()
for i in 1...30 {
    sleep(1)
    guard let front = NSRunningApplication.runningApplications(withBundleIdentifier: "com.google.Chrome").first else {
        print("\(i)s: Chrome is not running"); continue
    }
    let pid = front.processIdentifier
    let appEl = AXUIElementCreateApplication(pid)
    let name = NSWorkspace.shared.frontmostApplication?.processIdentifier == pid ? "Chrome in front" : "Chrome behind"
    if enableChromeAX, !enabled.contains(pid) {
        let err = AXUIElementSetAttributeValue(appEl, "AXManualAccessibility" as CFString, kCFBooleanTrue)
        print("   set AXManualAccessibility on Chrome: error \(err.rawValue)")
        enabled.insert(pid)
    }
    let (sysF, sysErr) = copy(system, kAXFocusedUIElementAttribute)
    let (appF, appErr) = copy(appEl, kAXFocusedUIElementAttribute)
    let sysText = sysF.map { describe($0 as! AXUIElement) } ?? "error \(sysErr.rawValue)"
    let appText = appF.map { describe($0 as! AXUIElement) } ?? "error \(appErr.rawValue)"
    print("\(i)s [\(name)] system-wide: \(sysText) | app: \(appText)")
}
