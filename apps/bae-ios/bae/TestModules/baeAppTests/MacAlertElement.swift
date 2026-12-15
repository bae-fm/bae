import UIKit

/// The text or button AppKit exposes to VoiceOver in a confirmation sheet
/// when UIKit shows the sheet for the iPhone app on a Mac.
@MainActor
final class MacAlertElement: NSObject {
    private let element: NSObject
    private let isButton: Bool

    private init(_ element: NSObject, label: String, isButton: Bool) {
        self.element = element
        self.isButton = isButton
        super.init()
        isAccessibilityElement = true
        accessibilityLabel = label
        accessibilityTraits = isButton ? .button : .staticText
    }

    /// The visible sheets' texts and buttons, in AppKit's accessibility order.
    static func shown() -> [MacAlertElement] {
        let windows: [NSObject] = MacAppKit.value("windows", of: MacAppKit.application)
        return
            windows
            .filter { window in
                MacAppKit.value("isSheet", of: window) && MacAppKit.value("isVisible", of: window)
            }
            .flatMap(elements(below:))
    }

    private static func elements(below element: NSObject) -> [MacAlertElement] {
        switch attribute("accessibilityRole", of: element) as? String {
        case "AXButton":
            return named(
                element,
                attributes: ["accessibilityLabel", "accessibilityTitle"],
                isButton: true
            )
        case "AXStaticText":
            return named(
                element,
                attributes: ["accessibilityValue", "accessibilityLabel"],
                isButton: false
            )
        default:
            let children =
                (attribute("accessibilityChildrenInNavigationOrder", of: element)
                ?? attribute("accessibilityChildren", of: element)) as? [NSObject]
            return children?.flatMap(elements(below:)) ?? []
        }
    }

    private static func named(
        _ element: NSObject,
        attributes: [String],
        isButton: Bool
    ) -> [MacAlertElement] {
        for name in attributes {
            if let label = attribute(name, of: element) as? String, !label.isEmpty {
                return [MacAlertElement(element, label: label, isButton: isButton)]
            }
        }
        return []
    }

    /// The iOS SDK does not declare NSAccessibility. Call its public
    /// object-returning getters by their Objective-C selectors.
    private static func attribute(_ name: String, of element: NSObject) -> AnyObject? {
        let selector = NSSelectorFromString(name)
        guard element.responds(to: selector) else { return nil }
        return element.perform(selector)?.takeUnretainedValue()
    }

    override func accessibilityActivate() -> Bool {
        let press = "AXPress"
        let selector = NSSelectorFromString("accessibilityPerformAction:")
        guard isButton,
            let actions = Self.attribute("accessibilityActionNames", of: element) as? [String],
            actions.contains(press),
            element.responds(to: selector),
            let implementation = element.method(for: selector)
        else { return false }

        // Alert buttons advertise AXPress through their action list even when
        // accessibilityPerformPress declines it.
        typealias PerformAction = @convention(c) (AnyObject, Selector, AnyObject) -> Void
        unsafeBitCast(implementation, to: PerformAction.self)(element, selector, press as NSString)
        return true
    }
}
