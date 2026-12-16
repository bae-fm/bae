import UIKit

/// One element VoiceOver reaches on a hosted screen: what it reads, and
/// activating it as VoiceOver's double tap does.
@MainActor
struct HostedElement {
    let object: NSObject

    var label: String { object.accessibilityLabel ?? "" }
    var value: String? { object.accessibilityValue }
    var traits: UIAccessibilityTraits { object.accessibilityTraits }
    /// Where the element is on the screen.
    var frame: CGRect { object.accessibilityFrame }
    var isEnabled: Bool { !traits.contains(.notEnabled) }
    var isSelected: Bool { traits.contains(.selected) }

    /// The element took no activation.
    struct Refused: Error, CustomStringConvertible {
        let label: String

        var description: String { "“\(label)” took no activation" }
    }

    /// Runs a custom action that VoiceOver offers on this element.
    func activateAction(_ name: String) throws {
        guard
            let action = object.accessibilityCustomActions?.first(where: { $0.name == name }),
            action.actionHandler?(action) == true
        else { throw Refused(label: "\(label): \(name)") }
    }

    /// Activates the element, as VoiceOver's double tap does: its own
    /// activation, or, for a row of a menu that `menus` shows, which takes
    /// none and which VoiceOver taps, what a tap on the row runs: its
    /// action, or the opening of its submenu.
    func activate(menus: [UIContextMenuInteraction]) throws {
        if object.accessibilityActivate() { return }
        // Only a row of an open menu takes a tap through its menu: asking an
        // interaction with no menu open to change its menu fails.
        guard isMenuRow else { throw Refused(label: label) }
        for menu in menus {
            var picked: UIMenuElement?
            menu.updateVisibleMenu { shown in
                picked = Self.row(titled: label, in: shown)
                if let submenu = picked as? UIMenu {
                    return submenu
                }
                return shown
            }
            if let leaf = picked as? UIMenuLeaf {
                menu.dismissMenu()
                leaf.performWithSender(nil, target: nil)
                return
            }
            if picked != nil { return }
        }
        throw Refused(label: label)
    }

    /// Whether the element is a row of an open menu, which UIKit draws in
    /// views of its own context menu's classes, which it makes public under
    /// no name.
    private var isMenuRow: Bool {
        var view = object as? UIView
        while let current = view {
            if NSStringFromClass(type(of: current)).contains("ContextMenu") { return true }
            view = current.superview
        }
        return false
    }

    /// The row of `menu` titled `title`, among its rows and those of the
    /// sections it shows inline.
    private static func row(titled title: String, in menu: UIMenu) -> UIMenuElement? {
        for child in menu.children {
            if let section = child as? UIMenu, section.options.contains(.displayInline) {
                if let found = row(titled: title, in: section) { return found }
            }
            else if child.title == title || child.accessibilityLabel == title {
                return child
            }
        }
        return nil
    }
}
