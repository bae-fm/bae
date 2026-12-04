import AppKit
import ApplicationServices
import QuartzCore
import Testing

@testable import bae

/// What a test sends to its window: events, which the window routes as it
/// routes the person's.
extension GridWindow {
    /// A click at `point`, in points from the window's top left. A point on
    /// an AppKit control runs the control's own tracking, which an event sent
    /// to the window does not (`HostedInput.track`).
    func click(at point: CGPoint) throws {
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
        try HostedInput.click(at: inWindow, in: window)
    }

    /// Clicks the card titled `title` where the last pass drew it, and
    /// returns the time of the click.
    @discardableResult
    func click(card title: String) async throws -> CFTimeInterval {
        // The card can arrive after the grid's first rows.
        try await Wait.until("the card \(title) to be drawn in view") {
            recording.card(title) != nil
        }
        let card = try #require(
            recording.card(title),
            "\(title) is not drawn in view"
        )
        let time = CACurrentMediaTime()
        try click(at: CGPoint(x: card.frame.midX, y: card.frame.midY))
        return time
    }

    /// The accessibility roles of the controls the tests press.
    enum Role: String {
        case button = "AXButton"
        case checkBox = "AXCheckBox"
        case tab = "AXRadioButton"
    }

    /// Clicks the middle of the control of `role` that the accessibility tree
    /// names `name`: the first, in the tree's order, when several are.
    func press(_ name: String, as role: Role = .button) throws {
        let tree = try AccessibilityTree.read(
            of: window,
            subject: "the grid's window"
        )
        func names(_ node: AccessibilityTree.Node) -> [String?] {
            [node.title, node.description, node.titleElementWords]
        }
        guard
            let node = tree.nodes.first(where: {
                $0.role == role.rawValue && $0.enabled
                    && names($0).contains(name)
            })
        else {
            let named = tree.nodes.filter { names($0).contains(name) }
                .map {
                    "\($0.role) at \(CGRect(x: $0.x, y: $0.y, width: $0.width, height: $0.height))"
                }
            throw ControlMissing(name: name, role: role, named: named)
        }
        try click(
            at: CGPoint(x: node.x + node.width / 2, y: node.y + node.height / 2)
        )
    }

    /// Whether the accessibility tree lists an enabled control of `role`
    /// named `name`.
    func has(_ name: String, as role: Role = .button) throws -> Bool {
        try AccessibilityTree.read(of: window, subject: "the grid's window")
            .nodes
            .contains {
                $0.role == role.rawValue && $0.enabled
                    && [$0.title, $0.description, $0.titleElementWords]
                        .contains(name)
            }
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
    /// coming to rest. The events enter the app's queue at the middle of the
    /// grid on the screen, and the window server gives each to the window
    /// under that point, as it gives the person's.
    func scrollWheel(by delta: Double) async throws {
        let scrollView = try #require(
            findScrollView(in: window.contentView),
            "the window has no grid"
        )
        let box = scrollView.convert(scrollView.bounds, to: nil)
        let primary = try #require(NSScreen.screens.first).frame
        let frame = window.frame
        let before = scrollView.contentView.bounds.origin.y
        // The middle of the grid, in the display coordinates of a CGEvent.
        let location = CGPoint(
            x: frame.minX + box.midX,
            y: primary.maxY - frame.minY - box.midY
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
            if phase == 2 {
                var routes: [String] = []
                for (name, post) in [
                    (
                        "the session tap",
                        { wheel.post(tap: .cgSessionEventTap) }
                    ),
                    ("the HID tap", { wheel.post(tap: .cghidEventTap) }),
                    ("the process", { wheel.postToPid(getpid()) }),
                ] as [(String, () -> Void)] {
                    post()
                    routes.append(name)
                    let start = ContinuousClock.now
                    while scrollView.contentView.bounds.origin.y == before,
                        ContinuousClock.now - start < .seconds(1.5)
                    {
                        try await Task.sleep(for: .milliseconds(20))
                    }
                    if scrollView.contentView.bounds.origin.y != before {
                        break
                    }
                }
                try #require(
                    scrollView.contentView.bounds.origin.y != before,
                    "the wheel sent at \(location) did not move the grid from \(before) through \(routes); trusted for accessibility: \(AXIsProcessTrusted())"
                )
            }
            else {
                wheel.post(tap: .cgSessionEventTap)
            }
        }
    }

    private func findScrollView(in view: NSView?) -> AlbumGridNSScrollView? {
        guard let view else { return nil }
        if let found = view as? AlbumGridNSScrollView { return found }
        for subview in view.subviews {
            if let found = findScrollView(in: subview) { return found }
        }
        return nil
    }
}
