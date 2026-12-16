import AppKit
import QuartzCore
import Testing

@testable import AlbumGrid
@testable import ShotsHarness
@testable import baeAppTestSupport

/// What a test sends to its window: events, which the window routes as it
/// routes the person's.
extension GridWindow {
    /// A click at `point`, in points from the window's top left, with
    /// `modifiers` held. A point on an AppKit control runs the control's own
    /// tracking, which an event sent to the window does not
    /// (`HostedInput.track`).
    func click(
        at point: CGPoint,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        let inWindow = NSPoint(
            x: point.x,
            y: window.frame.height - point.y
        )
        var view = window.contentView?.superview?.hitTest(inWindow)
        while let found = view {
            if let control = found as? NSControl {
                try HostedInput.track(control, at: inWindow)
                return
            }
            view = found.superview
        }
        try HostedInput.click(at: inWindow, in: window, modifiers: modifiers)
    }

    /// Clicks the card titled `title` where the last pass drew it, with
    /// `modifiers` held, and returns the time of the click.
    @discardableResult
    func click(
        card title: String,
        modifiers: NSEvent.ModifierFlags = []
    ) async throws -> CFTimeInterval {
        // The card can arrive after the grid's first rows.
        try await Wait.until("the card \(title) to be drawn in view") {
            recording.card(title) != nil
        }
        let card = try #require(
            recording.card(title),
            "\(title) is not drawn in view"
        )
        let time = CACurrentMediaTime()
        try click(
            at: CGPoint(x: card.frame.midX, y: card.frame.midY),
            modifiers: modifiers
        )
        return time
    }

    /// The accessibility roles of the controls the tests press.
    enum Role: String {
        case button = "AXButton"
        case popUpButton = "AXPopUpButton"
        case checkBox = "AXCheckBox"
        case tab = "AXRadioButton"
        case textField = "AXTextField"
        case link = "AXLink"
    }

    /// Clicks the middle of the control of `role` that the accessibility tree
    /// names `name`: the first, in the tree's order, when several are.
    func press(_ name: String, as role: Role = .button) throws {
        try click(centerOf: control(name, as: role))
    }

    /// The control of `role` that the accessibility tree names `name`: the
    /// first, in the tree's order, when several are. Reading the tree runs
    /// the app's pending SwiftUI updates.
    func control(_ name: String, as role: Role = .button) throws
        -> AccessibilityTree.Node
    {
        if let node = try enabledControl(
            of: role,
            in: window,
            subject: "the grid's window",
            named: { $0 == name }
        ) {
            return node
        }
        let tree = try AccessibilityTree.read(
            of: window,
            subject: "the grid's window"
        )
        let named = tree.nodes.filter { names($0).contains(name) }
            .map {
                "\($0.role) at \(CGRect(x: $0.x, y: $0.y, width: $0.width, height: $0.height))"
            }
        throw ControlMissing(name: name, role: role, named: named)
    }

    /// The first enabled control of `role` in `window`'s accessibility tree,
    /// in the tree's order, for which `matches` holds of one of its names.
    func enabledControl(
        of role: Role,
        in window: NSWindow,
        subject: String,
        named matches: (String) -> Bool
    ) throws -> AccessibilityTree.Node? {
        enabledControl(
            of: role,
            among: try AccessibilityTree.read(of: window, subject: subject)
                .nodes,
            named: matches
        )
    }

    /// The first enabled control of `role` among `nodes`, for which `matches`
    /// holds of one of its names.
    func enabledControl(
        of role: Role,
        among nodes: [AccessibilityTree.Node],
        named matches: (String) -> Bool
    ) -> AccessibilityTree.Node? {
        nodes.first {
            $0.role == role.rawValue && $0.enabled
                && names($0).contains(where: matches)
        }
    }

    /// Clicks the middle of `node`.
    func click(centerOf node: AccessibilityTree.Node) throws {
        let middle = frame(of: node)
        try click(at: CGPoint(x: middle.midX, y: middle.midY))
    }

    struct ControlMissing: Error, CustomStringConvertible {
        let name: String
        let role: Role
        let named: [String]

        var description: String {
            "the window lists no enabled \(role) named \(name); elements of that name: \(named)"
        }
    }

    /// The wheel turns the grid's scroll by `delta` points, down when
    /// positive, as a person's scroll gesture does: it begins, moves and
    /// ends when the person lifts off, which the app announces as the scroll
    /// coming to rest. A `CGEvent` made in the app carries no window, and
    /// `NSEvent` takes its location as a point on the screen: the location
    /// is the point in the window's coordinates, which `window.sendEvent`
    /// reads it as.
    func scrollWheel(by delta: Double) async throws {
        let scrollView = try #require(
            window.contentView?
                .firstDescendant(ofType: AlbumGridNSScrollView.self),
            "the window has no grid"
        )
        let box = scrollView.convert(scrollView.bounds, to: nil)
        let primary = try #require(NSScreen.screens.first).frame
        let before = recording.passes().last?.offset
        let location = CGPoint(
            x: box.midX,
            y: primary.maxY - box.midY
        )
        for (phase, moved) in [(1, 0.0), (2, delta), (4, 0.0)] {
            let wheel = try #require(
                CGEvent(
                    scrollWheelEvent2Source: nil,
                    units: .pixel,
                    wheelCount: 1,
                    wheel1: Int32(-moved),
                    wheel2: 0,
                    wheel3: 0
                )
            )
            wheel.location = location
            wheel.setIntegerValueField(
                .scrollWheelEventScrollPhase,
                value: Int64(phase)
            )
            let event = try #require(NSEvent(cgEvent: wheel))
            window.sendEvent(event)
            if phase == 2 {
                // The grid draws a pass at the new offset.
                try await Wait.until(
                    "the wheel at \(event.locationInWindow) of \(box) (event window \(String(describing: event.window?.windowNumber)), delta \(event.scrollingDeltaY), precise \(event.hasPreciseScrollingDeltas)) to move the grid from \(String(describing: before))",
                    within: 3
                ) {
                    recording.passes().last?.offset != before
                }
            }
        }
    }
}
