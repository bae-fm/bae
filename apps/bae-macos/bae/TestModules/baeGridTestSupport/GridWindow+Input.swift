import AppKit
import QuartzCore
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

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

    /// Moves the pointer onto the card titled `title`, and returns the card's
    /// tile once it shows its *Album options* button. The grid's tracking area
    /// takes no synthetic event, so the move goes to the grid's document
    /// itself.
    @discardableResult
    func pointAtCard(titled title: String) async throws -> MacAlbumTile {
        let content = try #require(window.contentView)
        let document = try #require(
            content.firstDescendant(ofType: AlbumGridDocumentView.self)
        )
        let tile = try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? MacAlbumTile }
                .first { $0.props.title == title }
        )
        let card = try #require(
            recording.card(title),
            "\(title) is not drawn in view"
        )
        let pointer = try #require(
            NSEvent.mouseEvent(
                with: .mouseMoved,
                location: inWindow(
                    CGPoint(x: card.frame.midX, y: card.frame.midY)
                ),
                modifierFlags: [],
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber,
                context: nil,
                eventNumber: 0,
                clickCount: 0,
                pressure: 0
            )
        )
        document.mouseMoved(with: pointer)
        try await settled("the card to show its options button") {
            tile.optionsButton?.superview === tile
        }
        return tile
    }

    /// Moves the pointer onto the card titled `title`, and returns the frame
    /// of the card's options button from the window's top left. The window
    /// then answers that the pointer is at the button, so a layout pass of the
    /// active app leaves the button on the card.
    func optionsButton(ofCard title: String) async throws -> CGRect {
        let tile = try await pointAtCard(titled: title)
        let button = try #require(tile.optionsButton)
        let frame = button.convert(button.bounds, to: nil)
        let pointed = try #require(window as? PointerOutsideWindow)
        pointed.pointer = CGPoint(x: frame.midX, y: frame.midY)
        return MotionRecorder.fromTop(frame, in: window)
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
    /// coming to rest.
    func scrollWheel(by delta: Double) async throws {
        let scrollView = try gridScrollView()
        let box = scrollView.convert(scrollView.bounds, to: nil)
        let before = recording.passes().last?.offset
        let phases: [(CGScrollPhase, Double)] = [
            (.began, 0), (.changed, delta), (.ended, 0),
        ]
        for (phase, moved) in phases {
            let event = try HostedInput.sendScroll(
                CGSize(width: 0, height: moved),
                at: CGPoint(x: box.midX, y: box.midY),
                in: window,
                phase: phase
            )
            if phase == .changed {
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
