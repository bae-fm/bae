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
    /// Whether activating the element opens a menu, as the button of a
    /// SwiftUI `Menu` does: UIKit gives such a button a trait that it
    /// declares under no public name.
    var opensMenu: Bool { traits.contains(Self.opensMenuTrait) }

    private static let opensMenuTrait = UIAccessibilityTraits(rawValue: 1 << 40)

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
}
