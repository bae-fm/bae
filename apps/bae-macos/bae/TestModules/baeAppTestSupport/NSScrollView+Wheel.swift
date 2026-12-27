import AppKit
import BaeKitStore
import BaeKitViews
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

extension NSScrollView {
    /// Two fingers on a trackpad scroll this view until it stands at `offset`,
    /// rest, and lift. SwiftUI takes the scroll as the person's own, and after
    /// a scroll by the clip view alone it may go back to where the view was
    /// declared as the content changes.
    ///
    /// The view moves in a frame that comes while the scroll goes on. AppKit
    /// ends a gesture's scroll as the fingers lift, which here is once the view
    /// has moved, and a wheel's by a timer, which a late frame can miss.
    ///
    /// AppKit takes a gesture's steps over a table from the window server
    /// alone. There the view moves by itself and posts what AppKit posts of a
    /// person's scroll.
    @MainActor
    func wheel(to offset: CGFloat) async throws {
        guard contentView.bounds.origin.y != offset else { return }
        if documentView is NSTableView {
            scrollTable(to: offset)
        }
        else {
            try await gesture(to: offset)
        }
        try #require(contentView.bounds.origin.y == offset)
    }

    /// Sends a step of a scroll with the pointer over the middle of this view,
    /// which moves the content up by `distance` (`HostedInput.sendScroll`).
    @MainActor
    @discardableResult
    func sendScroll(
        _ distance: CGFloat,
        phase: CGScrollPhase? = nil,
        time: TimeInterval = ProcessInfo.processInfo.systemUptime
    ) throws -> NSEvent {
        let box = convert(bounds, to: nil)
        return try HostedInput.sendScroll(
            CGSize(width: 0, height: distance),
            at: CGPoint(x: box.midX, y: box.midY),
            in: try #require(window),
            phase: phase,
            time: time
        )
    }

    @MainActor
    private func scrollTable(to offset: CGFloat) {
        let center = NotificationCenter.default
        center.post(name: Self.willStartLiveScrollNotification, object: self)
        scrollVertically(to: offset)
        center.post(name: Self.didLiveScrollNotification, object: self)
        center.post(name: Self.didEndLiveScrollNotification, object: self)
    }

    @MainActor
    private func gesture(to offset: CGFloat) async throws {
        let ended = Recorded(false)
        let observer = NotificationCenter.default.addObserver(
            forName: NSScrollView.didEndLiveScrollNotification,
            object: self,
            queue: nil
        ) { _ in
            ended.change { $0 = true }
        }
        defer { NotificationCenter.default.removeObserver(observer) }
        // The fingers rest for a second and then send a step of no distance, so
        // nothing coasts. Without that step AppKit sometimes doesn't end the
        // scroll.
        let moved = ProcessInfo.processInfo.systemUptime - 1
        try sendScroll(0, phase: .began, time: moved)
        try sendScroll(
            offset - contentView.bounds.origin.y,
            phase: .changed,
            time: moved
        )
        try await Wait.until(
            "the view to stand at \(offset)",
            notices: [
                Wait.Notice(
                    NSView.boundsDidChangeNotification,
                    of: contentView
                )
            ]
        ) {
            contentView.bounds.origin.y == offset
        }
        try sendScroll(0, phase: .changed, time: moved + 1)
        try sendScroll(0, phase: .ended, time: moved + 1)
        try await Wait.until(
            "the scroll to end",
            notices: [
                Wait.Notice(
                    NSScrollView.didEndLiveScrollNotification,
                    of: self
                )
            ]
        ) {
            ended.value
        }
    }
}
