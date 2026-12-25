import AppKit
import ApplicationServices
import BaeKit
import OSLog
import Testing

@testable import ShotsHarness

private let treeLogger = Logger.bae("AccessibilityTree")

extension AccessibilityTree {
    /// The elements of `window`'s tree whose role is one of `roles`, each
    /// before the ones it holds: what a test presses or sets through the
    /// accessibility API, as an assistive client does.
    @MainActor
    static func elements(
        of window: NSWindow,
        roles: Set<String>,
        subject: String
    ) throws -> [AXUIElement] {
        func walk(_ element: AXUIElement) throws -> [AXUIElement] {
            var attributes: CFArray?
            // The tree can list an element that answers no accessibility read.
            if AXUIElementCopyAttributeNames(element, &attributes)
                == .apiDisabled
            {
                treeLogger.info(
                    "The accessibility API could not list the attributes of \(String(describing: element)) in \(subject)'s window"
                )
                return []
            }
            let role = try Reader.string(element, kAXRoleAttribute)
            let own = role.map(roles.contains) == true ? [element] : []
            return try own
                + Reader.children(of: element, subject: subject).flatMap(walk)
        }
        let listed = try listedWindow(window, subject: subject)
        return try Reader.children(of: listed.element, subject: subject)
            .flatMap(walk)
    }

    /// The names of the radio buttons among a tree's `nodes` that are
    /// selected.
    static func selectedRadioNames(in nodes: [Node]) -> [String] {
        nodes.filter { node in
            guard node.role == kAXRadioButtonRole,
                case .number(let value) = node.value
            else { return false }
            return value == 1
        }
        .compactMap(\.controlName)
    }

    /// The first element of `role` in `window`'s tree that a screen reader
    /// names or reads as `words`.
    @MainActor
    static func element(
        of window: NSWindow,
        role: String,
        saying words: String,
        subject: String
    ) throws -> AXUIElement {
        let found = try elements(of: window, roles: [role], subject: subject)
            .first { element in
                try [kAXDescriptionAttribute, kAXValueAttribute]
                    .contains { try Reader.string(element, $0) == words }
            }
        return try #require(found, "\(subject) has no \(role) \(words)")
    }

    /// The words of the help tag of `element(of:role:saying:subject:)`.
    @MainActor
    static func helpTag(
        of window: NSWindow,
        role: String,
        saying words: String,
        subject: String
    ) throws -> String? {
        try Reader.string(
            element(of: window, role: role, saying: words, subject: subject),
            kAXHelpAttribute
        )
    }

    /// The elements of a tree's `nodes` that the one at `index` holds at any
    /// depth, in the tree's order.
    static func nodes(under index: Int, in nodes: [Node]) -> [Node] {
        // Each element comes after the one that holds it.
        var inside: Set<Int> = [index]
        for later in nodes.indices {
            if let parent = nodes[later].parent, inside.contains(parent) {
                inside.insert(later)
            }
        }
        return inside.subtracting([index]).sorted().map { nodes[$0] }
    }
}

extension AccessibilityTree.Node {
    /// The names different kinds of accessibility elements expose.
    var names: [String] {
        [title, description, titleElementWords].compactMap { $0 }
    }

    /// The words of the element's value; nil when it has none, or a number.
    var valueWords: String? {
        guard case .text(let words)? = value else { return nil }
        return words
    }

    /// The element's names, then the words of its value.
    var namesAndValueWords: [String] {
        names + [valueWords].compactMap { $0 }
    }

    /// The words of a static text; nil for any other element.
    var textWords: String? {
        role == NSAccessibility.Role.staticText.rawValue ? valueWords : nil
    }

    /// The centre of the element's frame in the window's coordinates.
    @MainActor
    public func center(in window: NSWindow) -> NSPoint {
        NSPoint(x: x + width / 2, y: window.frame.height - y - height / 2)
    }
}
