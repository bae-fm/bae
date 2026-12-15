import UIKit
import XCTest

/// Pilot: the app's accessibility tree, read inside the app, in the shape
/// XCUITest's snapshot has, so that the harness's own element list reads it.
final class InAppNode: NSObject, XCUIElementSnapshot, @unchecked Sendable {
    var identifier = ""
    var frame = CGRect.zero
    var value: Any?
    var title = ""
    var label = ""
    var elementType = XCUIElement.ElementType.other
    var isEnabled = true
    var horizontalSizeClass = XCUIElement.SizeClass.compact
    var verticalSizeClass = XCUIElement.SizeClass.regular
    var placeholderValue: String?
    var isSelected = false
    var hasFocus = false
    var children: [any XCUIElementSnapshot] = []
    var dictionaryRepresentation: [XCUIElement.AttributeName: Any] { [:] }
    /// What the node stands for, which a tap activates.
    var object: NSObject?
}

@MainActor
enum InAppTree {
    /// The tree of `window`, under a node for the app, as a snapshot of the
    /// app has its windows.
    static func app(of window: UIWindow) -> InAppNode {
        let root = InAppNode()
        root.elementType = .application
        let shown = InAppNode()
        shown.object = window
        shown.elementType = .window
        shown.identifier = window.accessibilityIdentifier ?? ""
        shown.frame = window.frame
        shown.children = contents(of: window).flatMap(nodes(at:))
        root.children = [shown]
        return root
    }

    private static func nodes(at object: NSObject) -> [InAppNode] {
        if object.accessibilityElementsHidden { return [] }
        if let view = object as? UIView, view.isHidden || view.alpha == 0 {
            return []
        }
        if object.isAccessibilityElement { return [element(object)] }
        let held = contents(of: object).flatMap(nodes(at:))
        guard let view = object as? UIView else {
            // A container SwiftUI makes, such as a mini player's.
            let frame = object.accessibilityFrame
            guard !frame.isEmpty else { return held }
            let node = InAppNode()
            node.object = object
            node.frame = frame
            node.children = held
            return [node]
        }
        let node = InAppNode()
        node.object = view
        node.frame = UIAccessibility.convertToScreenCoordinates(view.bounds, in: view)
        node.elementType =
            switch view {
            case is UICollectionView: .collectionView
            case is UITableView: .table
            case is UIScrollView: .scrollView
            case is UISegmentedControl: .segmentedControl
            case is UINavigationBar: .navigationBar
            default: .other
            }
        node.label = view.accessibilityLabel ?? ""
        node.children = held
        return [node]
    }

    private static func reachesAny(_ node: InAppNode) -> Bool {
        node.object?.isAccessibilityElement == true
            || node.children.compactMap { $0 as? InAppNode }.contains(where: reachesAny)
    }

    /// What `object` contains for VoiceOver, without what a modal view
    /// among its subviews hides.
    private static func contents(of object: NSObject) -> [NSObject] {
        if let elements = object.accessibilityElements, !elements.isEmpty {
            return elements.compactMap { $0 as? NSObject }
        }
        let count = object.accessibilityElementCount()
        if count != NSNotFound, count > 0 {
            return (0..<count)
                .compactMap {
                    object.accessibilityElement(at: $0) as? NSObject
                }
        }
        let subviews = (object as? UIView)?.subviews ?? []
        let modals = subviews.filter { $0.accessibilityViewIsModal && !$0.isHidden }
        if let modal = modals.last(where: { nodes(at: $0).contains(where: reachesAny) }) {
            return [modal]
        }
        return subviews
    }

    private static func element(_ object: NSObject) -> InAppNode {
        let node = InAppNode()
        let traits = object.accessibilityTraits
        node.object = object
        node.frame = object.accessibilityFrame
        node.label = object.accessibilityLabel ?? ""
        node.value = object.accessibilityValue
        node.isEnabled = !traits.contains(.notEnabled)
        node.isSelected = traits.contains(.selected)
        node.elementType = type(of: object, traits)
        if let field = object as? UITextField {
            node.placeholderValue = field.placeholder
        }
        return node
    }

    private static func type(
        of object: NSObject,
        _ traits: UIAccessibilityTraits
    ) -> XCUIElement.ElementType {
        switch object {
        case let field as UITextField where field.isSecureTextEntry: return .secureTextField
        case is UITextField where traits.contains(.searchField): return .searchField
        case is UITextField: return .textField
        case is UITextView where (object as? UITextView)?.isEditable == true: return .textView
        case is UISwitch: return .switch
        case is UISlider: return .slider
        case is UIProgressView: return .progressIndicator
        case is UIActivityIndicatorView: return .activityIndicator
        default: break
        }
        if traits.contains(.toggleButton) { return .switch }
        if traits.contains(.button) { return .button }
        if traits.contains(.searchField) { return .searchField }
        if traits.contains(.link) { return .link }
        if traits.contains(.adjustable) { return .slider }
        if traits.contains(.image) { return .image }
        if traits.contains(.staticText) || traits.contains(.header) { return .staticText }
        return .other
    }
}
