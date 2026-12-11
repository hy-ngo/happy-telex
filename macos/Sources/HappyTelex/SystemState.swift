import AppKit
import ApplicationServices
import Carbon
import HappyTelexKit

/// Reads the parts of the system that decide whether the shell is active
/// (SPEC 6, rules 3 to 5). All on the main thread.
enum SystemState {
    /// Rule 3: a password field (or any app) turned on Secure Event Input.
    /// macOS usually stops delivering keys to taps then; this is the check
    /// for when it does not.
    static func secureInputOn() -> Bool {
        IsSecureEventInputEnabled()
    }

    /// Rule 5: the current input source is a plain keyboard layout that can
    /// type ASCII (ABC, US, British...). Input methods (Japanese, Chinese,
    /// Korean, other Vietnamese IMEs) and non-Latin layouts are passive.
    static func latinLayoutActive() -> Bool {
        !inputSourceStatus().isPaused
    }

    /// The current input source, as the menu bar shows it (issue #36).
    static func inputSourceStatus() -> InputSourceStatus {
        guard let src = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue() else {
            return .pausedOtherInputSource(name: nil)
        }
        func string(_ key: CFString) -> String? {
            guard let ptr = TISGetInputSourceProperty(src, key) else { return nil }
            return Unmanaged<CFString>.fromOpaque(ptr).takeUnretainedValue() as String
        }
        var ascii = false
        if let ptr = TISGetInputSourceProperty(src, kTISPropertyInputSourceIsASCIICapable) {
            ascii = CFBooleanGetValue(Unmanaged<CFBoolean>.fromOpaque(ptr).takeUnretainedValue())
        }
        return InputSourceStatus(
            type: string(kTISPropertyInputSourceType),
            asciiCapable: ascii,
            name: string(kTISPropertyLocalizedName)
        )
    }

    /// The focused element, or nil if Accessibility gives no answer.
    static func focusedElement() -> AXUIElement? {
        let system = AXUIElementCreateSystemWide()
        var ref: CFTypeRef?
        guard AXUIElementCopyAttributeValue(system, kAXFocusedUIElementAttribute as CFString, &ref) == .success,
              let ref, CFGetTypeID(ref) == AXUIElementGetTypeID()
        else { return nil }
        return (ref as! AXUIElement)
    }

    /// D52: is an autocomplete suggestion selected at the end of the focused
    /// field of app `pid`? Asks the app's own element: Chrome does not answer
    /// the system-wide one (checked with scripts/probe-focus.swift). Reads
    /// positions and lengths only, never the text.
    static func suggestionSelected(pid: pid_t) -> Bool {
        let app = AXUIElementCreateApplication(pid)
        AXUIElementSetMessagingTimeout(app, 0.05)
        var ref: CFTypeRef?
        guard AXUIElementCopyAttributeValue(app, kAXFocusedUIElementAttribute as CFString, &ref) == .success,
              let ref, CFGetTypeID(ref) == AXUIElementGetTypeID()
        else { return false }
        let element = ref as! AXUIElement

        var rangeRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, kAXSelectedTextRangeAttribute as CFString, &rangeRef) == .success,
              let rangeRef, CFGetTypeID(rangeRef) == AXValueGetTypeID()
        else { return false }
        var range = CFRange()
        guard AXValueGetValue(rangeRef as! AXValue, .cfRange, &range), range.length > 0 else { return false }

        var countRef: CFTypeRef?
        let total: Int?
        if AXUIElementCopyAttributeValue(element, kAXNumberOfCharactersAttribute as CFString, &countRef) == .success,
           let n = countRef as? Int {
            total = n
        } else if AXUIElementCopyAttributeValue(element, kAXValueAttribute as CFString, &countRef) == .success,
                  let s = countRef as? String {
            // Only its length is used; the text is dropped right here.
            total = s.utf16.count
        } else {
            total = nil
        }
        return AutocompleteGuard.clearSelectionFirst(
            selectionStart: range.location, selectionLength: range.length, fieldLength: total
        )
    }

    /// Asks Accessibility for the focused element, its selection and the
    /// text before the caret. Nil fields when the app does not answer.
    /// Only called for a Delete right after a boundary or a toggle (D36,
    /// D40). When fewer than `tailLength` units are before the caret, the
    /// text is all of them, so it cannot match what the shell typed.
    static func focusSnapshot(tailLength: Int) -> FocusSnapshot? {
        guard let element = focusedElement() else { return nil }
        let id = AnyHashable(element)

        var rangeRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, kAXSelectedTextRangeAttribute as CFString, &rangeRef) == .success,
              let rangeRef, CFGetTypeID(rangeRef) == AXValueGetTypeID()
        else { return FocusSnapshot(element: id, selectionLength: nil, textBeforeCaret: nil) }
        var range = CFRange()
        guard AXValueGetValue(rangeRef as! AXValue, .cfRange, &range) else {
            return FocusSnapshot(element: id, selectionLength: nil, textBeforeCaret: nil)
        }
        guard range.length == 0, tailLength > 0, range.location >= 0 else {
            return FocusSnapshot(element: id, selectionLength: range.length, textBeforeCaret: nil)
        }
        if range.location == 0 {
            return FocusSnapshot(element: id, selectionLength: 0, textBeforeCaret: "")
        }
        let length = min(tailLength, range.location)
        var tailRange = CFRange(location: range.location - length, length: length)
        guard let param = AXValueCreate(.cfRange, &tailRange) else {
            return FocusSnapshot(element: id, selectionLength: range.length, textBeforeCaret: nil)
        }
        var textRef: CFTypeRef?
        let rc = AXUIElementCopyParameterizedAttributeValue(
            element, kAXStringForRangeParameterizedAttribute as CFString, param, &textRef
        )
        let text = (rc == .success) ? (textRef as? String) : nil
        return FocusSnapshot(element: id, selectionLength: range.length, textBeforeCaret: text)
    }
}
