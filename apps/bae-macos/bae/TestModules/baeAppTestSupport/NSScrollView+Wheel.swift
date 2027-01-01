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
        phase: CGScrollPhase,
        time: TimeInterval = ProcessInfo.processInfo.systemUptime
    ) throws -> NSEvent {
        try sendScroll(
            CGSize(width: 0, height: distance),
            phase: phase,
            time: time
        )
    }

    /// Sends a step of a scroll with the pointer over the middle of this view,
    /// which moves the content by `distance` (`HostedInput.sendScroll`).
    @MainActor
    @discardableResult
    private func sendScroll(
        _ distance: CGSize,
        phase: CGScrollPhase,
        time: TimeInterval
    ) throws -> NSEvent {
        let box = convert(bounds, to: nil)
        return try HostedInput.sendScroll(
            distance,
            at: CGPoint(x: box.midX, y: box.midY),
            in: try #require(window),
            phase: phase,
            time: time
        )
    }

    /// Two fingers on a trackpad move the content up by `distance`, rest, and
    /// lift once `moved` returns, which waits until the step it is given has
    /// moved the view.
    @MainActor
    func gesture(
        by distance: CGFloat,
        moved: @MainActor (NSEvent) async throws -> Void
    ) async throws {
        let start = ProcessInfo.processInfo.systemUptime - 1
        try sendScroll(0, phase: .began, time: start)
        try await moved(
            try sendScroll(distance, phase: .changed, time: start)
        )
        try restAndLift(from: start)
    }

    /// Two fingers on a trackpad move the content sideways by `distance`, to
    /// the left when it is negative, rest, and lift once `moved` returns,
    /// which waits until the view has moved. Returns once AppKit has ended the
    /// scroll.
    ///
    /// AppKit takes the way a gesture scrolls from its first step, and one of
    /// no distance scrolls up and down, so the first step has the distance.
    @MainActor
    func gesture(
        sidewaysBy distance: CGFloat,
        moved: @MainActor () async throws -> Void
    ) async throws {
        let end = LiveScrollEnd(of: self)
        let start = ProcessInfo.processInfo.systemUptime - 1
        try sendScroll(
            CGSize(width: distance, height: 0),
            phase: .began,
            time: start
        )
        try await moved()
        try restAndLift(from: start)
        try await end.wait()
    }

    /// Ends a gesture whose fingers moved at `start`.
    ///
    /// AppKit coasts on when the fingers lift soon after they moved, however
    /// far that takes the view. By the steps' times the fingers rest for a
    /// second and then send a step of no distance, so nothing coasts. Without
    /// that step AppKit sometimes doesn't end the scroll.
    @MainActor
    private func restAndLift(from start: TimeInterval) throws {
        try sendScroll(0, phase: .changed, time: start + 1)
        try sendScroll(0, phase: .ended, time: start + 1)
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
        let end = LiveScrollEnd(of: self)
        try await gesture(by: offset - contentView.bounds.origin.y) { _ in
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
        }
        try await end.wait()
    }
}

/// Whether AppKit has ended a scroll view's scroll since this was made.
@MainActor
final class LiveScrollEnd {
    private let ended: Recorded<Bool>
    private let observer: any NSObjectProtocol

    init(of scroll: NSScrollView) {
        let ended = Recorded(false)
        self.ended = ended
        observer = NotificationCenter.default.addObserver(
            forName: NSScrollView.didEndLiveScrollNotification,
            object: scroll,
            queue: nil
        ) { _ in
            ended.change { $0 = true }
        }
    }

    /// Returns once AppKit has ended the scroll.
    func wait() async throws {
        try await Wait.until("the scroll to end") { ended.value }
    }

    isolated deinit {
        NotificationCenter.default.removeObserver(observer)
    }
}
