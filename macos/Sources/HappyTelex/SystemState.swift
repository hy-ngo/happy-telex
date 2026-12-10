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
        guard let src = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue() else { return false }
        guard let typePtr = TISGetInputSourceProperty(src, kTISPropertyInputSourceType),
              let asciiPtr = TISGetInputSourceProperty(src, kTISPropertyInputSourceIsASCIICapable)
        else { return false }
        let type = Unmanaged<CFString>.fromOpaque(typePtr).takeUnretainedValue()
        let ascii = Unmanaged<CFBoolean>.fromOpaque(asciiPtr).takeUnretainedValue()
        return CFEqual(type, kTISTypeKeyboardLayout) && CFBooleanGetValue(ascii)
    }

    /// Asks Accessibility for the selection and the text before the caret
    /// in the focused element. Nil fields when the app does not answer.
    /// Only called for a Delete right after Enter or Tab.
    static func focusSnapshot(tailLength: Int) -> FocusSnapshot? {
        let system = AXUIElementCreateSystemWide()
        var focusedRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(system, kAXFocusedUIElementAttribute as CFString, &focusedRef) == .success,
              let focusedRef, CFGetTypeID(focusedRef) == AXUIElementGetTypeID()
        else { return nil }
        let element = focusedRef as! AXUIElement

        var rangeRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, kAXSelectedTextRangeAttribute as CFString, &rangeRef) == .success,
              let rangeRef, CFGetTypeID(rangeRef) == AXValueGetTypeID()
        else { return FocusSnapshot(selectionLength: nil, textBeforeCaret: nil) }
        var range = CFRange()
        guard AXValueGetValue(rangeRef as! AXValue, .cfRange, &range) else {
            return FocusSnapshot(selectionLength: nil, textBeforeCaret: nil)
        }
        guard range.length == 0, tailLength > 0, range.location >= tailLength else {
            return FocusSnapshot(selectionLength: range.length, textBeforeCaret: nil)
        }
        var tailRange = CFRange(location: range.location - tailLength, length: tailLength)
        guard let param = AXValueCreate(.cfRange, &tailRange) else {
            return FocusSnapshot(selectionLength: range.length, textBeforeCaret: nil)
        }
        var textRef: CFTypeRef?
        let rc = AXUIElementCopyParameterizedAttributeValue(
            element, kAXStringForRangeParameterizedAttribute as CFString, param, &textRef
        )
        let text = (rc == .success) ? (textRef as? String) : nil
        return FocusSnapshot(selectionLength: range.length, textBeforeCaret: text)
    }
}
