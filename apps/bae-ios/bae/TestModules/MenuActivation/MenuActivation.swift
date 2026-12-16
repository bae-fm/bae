import UIKit

/// Activates a row in a visible UIKit context menu.
@MainActor
public enum MenuActivation {
    public enum Outcome {
        case activated
        case missingRow
        case unsupportedRow
    }

    private enum Selection {
        case openedSubmenu
        case leaf(UIMenuLeaf)
        case unsupported
    }

    public static func activate(
        titled title: String,
        in interactions: [UIContextMenuInteraction]
    ) -> Outcome {
        for interaction in interactions {
            var selection: Selection?
            // UIKit calls the block while the interaction shows a menu.
            interaction.updateVisibleMenu { shown in
                guard let picked = row(titled: title, in: shown) else { return shown }
                switch picked {
                case let submenu as UIMenu:
                    selection = .openedSubmenu
                    return submenu
                case let leaf as UIMenuLeaf:
                    selection = .leaf(leaf)
                default:
                    selection = .unsupported
                }
                return shown
            }
            switch selection {
            case .openedSubmenu:
                return .activated
            case .leaf(let leaf):
                interaction.dismissMenu()
                leaf.performWithSender(nil, target: nil)
                return .activated
            case .unsupported:
                return .unsupportedRow
            case .none:
                continue
            }
        }
        return .missingRow
    }

    /// Finds a row by title or accessibility label, including rows in inline sections.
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
