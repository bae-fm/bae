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

    /// The kind XCUITest lists a container as when it is a sheet, an alert or
    /// a popover, which no trait tells: the checker compares a confirmation
    /// dialog drawn as a sheet, or a popover, differently from other
    /// containers. UIKit's automation types of these three are 3, 6 and 18.
    private static func kind(of object: NSObject) -> XCUIElement.ElementType? {
        switch InAppScreen.automationType(of: object) {
        case 3: .sheet
        case 6: .alert
        case 37: .segmentedControl
        case 36: .activityIndicator
        case 18: .popover
        default: nil
        }
    }

    /// `objects` in the order of their frames down the screen: by the middle
    /// of the frame for the elements a container lists, which the accessibility
    /// server reads that way, and by the top edge for subviews; level frames
    /// keep the top edge's order, and then the left's.
    private static func inReadingOrder(_ objects: [NSObject], byMiddle: Bool = false) -> [NSObject]
    {
        func frame(_ object: NSObject) -> CGRect {
            guard let view = object as? UIView else { return object.accessibilityFrame }
            return UIAccessibility.convertToScreenCoordinates(view.bounds, in: view)
        }
        func finite(_ value: CGFloat) -> Double { value.isFinite ? Double(value) : 0 }
        func key(_ rect: CGRect) -> [Double] {
            let main = byMiddle ? (finite(rect.midY) * 50).rounded() : finite(rect.minY)
            return [main, finite(rect.minY), finite(rect.minX)]
        }
        let placed = objects.enumerated().map { ($0.offset, $0.element, key(frame($0.element))) }
        return
            placed.sorted { $0.2.lexicographicallyPrecedes($1.2) || ($0.2 == $1.2 && $0.0 < $1.0) }
            .map(\.1)
    }

    /// `objects` row by row down the screen, left to right along a row: the
    /// order the accessibility server lists a container's elements in. Frames
    /// whose middles are within 3 pt of each other are in one row.
    private static func inRows(_ objects: [NSObject]) -> [NSObject] {
        func frame(_ object: NSObject) -> CGRect {
            guard let view = object as? UIView else { return object.accessibilityFrame }
            return UIAccessibility.convertToScreenCoordinates(view.bounds, in: view)
        }
        func finite(_ value: CGFloat) -> Double { value.isFinite ? Double(value) : 0 }
        let placed = objects.enumerated()
            .map { index, object -> (Int, NSObject, [Double]) in
                let rect = frame(object)
                return (index, object, [(finite(rect.midY) / 3).rounded(), finite(rect.minX)])
            }
        return
            placed.sorted { $0.2.lexicographicallyPrecedes($1.2) || ($0.2 == $1.2 && $0.0 < $1.0) }
            .map(\.1)
    }

    private static func containerKind(of view: UIView) -> XCUIElement.ElementType {
        switch view {
        case is UICollectionView: .collectionView
        case is UITableView: .table
        case is UIScrollView: .scrollView
        case is UISegmentedControl: .segmentedControl
        case is UINavigationBar: .navigationBar
        default: .other
        }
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
            node.elementType = kind(of: object) ?? .other
            node.label = object.accessibilityLabel ?? ""
            node.children = held
            return [node]
        }
        let node = InAppNode()
        node.object = view
        node.frame = UIAccessibility.convertToScreenCoordinates(view.bounds, in: view)
        node.elementType = kind(of: view) ?? containerKind(of: view)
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
            let listed = elements.compactMap { $0 as? NSObject }
            // XCUITest lists a container whose first element is a text field,
            // as a search bar's is, from the top edge down, and any other
            // container in the order it gives.
            return listed.first is any UITextInput ? inReadingOrder(listed) : inRows(listed)
        }
        let count = object.accessibilityElementCount()
        if count != NSNotFound, count > 0 {
            return (0..<count).compactMap { object.accessibilityElement(at: $0) as? NSObject }
        }
        let subviews = (object as? UIView)?.subviews ?? []
        let modals = subviews.filter { $0.accessibilityViewIsModal && !$0.isHidden }
        if let modal = modals.last(where: { nodes(at: $0).contains(where: reachesAny) }) {
            return [modal]
        }
        return inReadingOrder(subviews)
    }

    private static func element(_ object: NSObject) -> InAppNode {
        let node = InAppNode()
        let traits = object.accessibilityTraits
        node.object = object
        node.frame = object.accessibilityFrame
        node.label = object.accessibilityLabel ?? ""
        node.value = object.accessibilityValue
        // XCUITest lists no value for a text field showing its placeholder, or
        // for an activity indicator, whose accessibility value is its state.
        if let field = object as? UITextField, field.text?.isEmpty != false {
            node.value = nil
        }
        node.isEnabled = !traits.contains(.notEnabled)
        node.isSelected = traits.contains(.selected)
        node.elementType = kind(of: object) ?? type(of: object, traits)
        if node.elementType == .activityIndicator { node.value = nil }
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
        if object is UILabel { return .staticText }
        return .other
    }
}
