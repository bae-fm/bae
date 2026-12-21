import AppKit
import QuartzCore
import Testing

@testable import AlbumGrid
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

/// What a test sends to its window: events, which the window routes as it
/// routes the person's.
extension GridWindow {
    /// Delivers press and release as separate events so the pressed appearance
    /// settles before the control handles release.
    func pressAndRelease(at point: CGPoint) async throws {
        let location = inWindow(point)
        try HostedInput.sendPointer(.leftMouseDown, at: location, in: window)
        do {
            try await settled()
        }
        catch {
            try HostedInput.sendPointer(.leftMouseUp, at: location, in: window)
            throw error
        }
        try HostedInput.sendPointer(.leftMouseUp, at: location, in: window)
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

    private func gridScrollView() throws -> AlbumGridNSScrollView {
        try #require(
            window.contentView?
                .firstDescendant(ofType: AlbumGridNSScrollView.self),
            "the window has no grid"
        )
    }

    /// AppKit can put the overlay scroller across a cover's centre while
    /// the side pane slides. Leave a legacy scroller in place because it
    /// takes width from the grid.
    func hideOverlayScrollerForCoverMeasurements() throws {
        let scrollView = try gridScrollView()
        if scrollView.scrollerStyle == .overlay {
            scrollView.hasVerticalScroller = false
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
        let scrollView = try gridScrollView()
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
