import Cocoa
import ApplicationServices

/// Accessibility-based text injector for apps where synthetic CGEvent keystrokes
/// are unreliable or dropped (e.g. Spotlight on macOS, including `com.apple.campo`
/// on macOS 26 Tahoe).
///
/// Uses a `lastWrittenText` cache instead of reading back `kAXValueAttribute`
/// immediately after writing, avoiding race conditions with Spotlight's async
/// live-search updates.
final class AXTextInjector {
    /// Bundle IDs that require Accessibility API injection.
    static let axBundleIDs: Set<String> = [
        "com.apple.Spotlight",
        "com.apple.campo",
    ]

    private var lastWrittenText: String?

    static func shouldUseAX(for bundleID: String?) -> Bool {
        guard let id = bundleID else { return false }
        return axBundleIDs.contains(id)
    }

    func resetCache() {
        lastWrittenText = nil
    }

    /// Replaces `backspaces` trailing characters with `commitText` in the currently
    /// focused AX text element. Returns `true` if AX injection succeeded.
    func injectReplacement(backspaces: Int, commitText: String) -> Bool {
        guard let element = focusedTextElement() else {
            return false
        }

        let currentText: String
        if let cached = lastWrittenText, isCaretAtEnd(element: element, textLenUtf16: cached.utf16.count) {
            currentText = cached
        } else {
            lastWrittenText = nil
            var valueRef: CFTypeRef?
            let err = AXUIElementCopyAttributeValue(element, kAXValueAttribute as CFString, &valueRef)
            guard err == .success, let str = valueRef as? String else {
                return false
            }
            if !isCaretAtEnd(element: element, textLenUtf16: str.utf16.count) {
                return false
            }
            currentText = str
        }

        var updated = currentText
        if backspaces > 0 {
            let dropCount = min(backspaces, updated.count)
            updated.removeLast(dropCount)
        }
        updated.append(commitText)

        let writeErr = AXUIElementSetAttributeValue(
            element,
            kAXValueAttribute as CFString,
            updated as CFTypeRef
        )
        guard writeErr == .success else {
            lastWrittenText = nil
            return false
        }

        lastWrittenText = updated
        return true
    }

    private func isCaretAtEnd(element: AXUIElement, textLenUtf16: Int) -> Bool {
        var rangeRef: CFTypeRef?
        let err = AXUIElementCopyAttributeValue(
            element,
            kAXSelectedTextRangeAttribute as CFString,
            &rangeRef
        )
        guard err == .success, let ref = rangeRef else {
            return false
        }
        var range = CFRange(location: 0, length: 0)
        guard AXValueGetValue(ref as! AXValue, .cfRange, &range) else {
            return false
        }
        return range.length == 0 && range.location == textLenUtf16
    }

    private func focusedTextElement() -> AXUIElement? {
        let systemWide = AXUIElementCreateSystemWide()
        var focusedRef: CFTypeRef?
        let err = AXUIElementCopyAttributeValue(
            systemWide,
            kAXFocusedUIElementAttribute as CFString,
            &focusedRef
        )
        guard err == .success, let ref = focusedRef else {
            return nil
        }
        return (ref as! AXUIElement)
    }
}
