import AppKit

/// bae's open menu, as VoiceOver and the tests read it: bae draws a menu in
/// a panel of its own whose content is a menu, each line an accessibility
/// element.
@MainActor
enum OpenMenu {
    /// The lines of the menu open now, or nil when none is open.
    static func lines() -> [NSAccessibilityElement]? {
        for window in NSApp.windows where window.isVisible {
            guard let content = window.contentView,
                content.accessibilityRole() == .menu
            else { continue }
            let children = content.accessibilityChildren() as? [Any] ?? []
            return children.compactMap { $0 as? NSAccessibilityElement }
        }
        return nil
    }
}
