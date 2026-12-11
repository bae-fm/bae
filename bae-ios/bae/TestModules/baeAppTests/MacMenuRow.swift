import UIKit

/// A row of a menu that UIKit shows as an AppKit menu, as it does for the
/// iPhone app on a Mac (`MacAppKit`). A row reads its title, its state and
/// whether it is enabled as VoiceOver reads a row of the menu UIKit shows on
/// an iPhone, and choosing it does what a click on it does.
@MainActor
final class MacMenuRow: NSObject {
    private let element: UIMenuElement
    /// What VoiceOver reads of the row.
    private let label: String
    /// The interaction whose menu shows the row.
    private let interaction: UIContextMenuInteraction

    private init(_ element: UIMenuElement, of interaction: UIContextMenuInteraction) {
        self.element = element
        self.interaction = interaction
        label = element.accessibilityLabel ?? element.title
        super.init()
        isAccessibilityElement = true
        accessibilityLabel = label
        var traits = UIAccessibilityTraits.button
        if let leaf = element as? UIMenuLeaf {
            if leaf.attributes.contains(.disabled) { traits.insert(.notEnabled) }
            if leaf.state == .on { traits.insert(.selected) }
        }
        accessibilityTraits = traits
    }

    /// The rows of the menu each of `interactions` shows, in its order, with
    /// those of the sections it shows inline; none while none shows a menu.
    static func rows(of interactions: [UIContextMenuInteraction]) -> [MacMenuRow] {
        interactions.flatMap { interaction in
            var found: [MacMenuRow] = []
            // UIKit calls the block only while the interaction shows a menu.
            interaction.updateVisibleMenu { shown in
                found = rows(in: shown, of: interaction)
                return shown
            }
            return found
        }
    }

    private static func rows(
        in menu: UIMenu,
        of interaction: UIContextMenuInteraction
    ) -> [MacMenuRow] {
        menu.children.flatMap { child in
            if let section = child as? UIMenu, section.options.contains(.displayInline) {
                return rows(in: section, of: interaction)
            }
            return [MacMenuRow(child, of: interaction)]
        }
    }

    /// Does what a click on the row does: shows its submenu in the menu's
    /// place, or closes the menu and then runs the row's action, which then
    /// runs outside the menu's event loop.
    func choose(closingWith appKit: MacAppKit) async throws {
        if let submenu = element as? UIMenu {
            interaction.updateVisibleMenu { _ in submenu }
            return
        }
        guard let leaf = element as? UIMenuLeaf, !leaf.attributes.contains(.disabled) else {
            throw HostedElement.Refused(label: label)
        }
        try await appKit.closeShownMenu()
        leaf.performWithSender(nil, target: nil)
    }
}
