import AppKit
import BaeKitStore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

extension NSScrollView {
    /// The wheel turns this scroll view until it stands at `offset` with no
    /// live scroll going on. On a SwiftUI scroll view AppKit counts the wheel
    /// as a live scroll, which ends some time after the view stands there, and
    /// until then a scroll that SwiftUI asks for, as when it keeps the top row
    /// as rows arrive, can leave the view where it was. SwiftUI takes a
    /// wheel's scroll as the person's own, and after a scroll by the clip view
    /// alone it may go back to where the view was declared as the content
    /// changes.
    @MainActor
    func wheel(to offset: CGFloat) async throws {
        let box = convert(bounds, to: nil)
        let live = Recorded(false)
        let observers = [
            (NSScrollView.willStartLiveScrollNotification, true),
            (NSScrollView.didEndLiveScrollNotification, false),
        ]
        .map { name, scrolls in
            NotificationCenter.default.addObserver(
                forName: name,
                object: self,
                queue: nil
            ) { _ in
                live.change { $0 = scrolls }
            }
        }
        defer { observers.forEach(NotificationCenter.default.removeObserver) }
        try HostedInput.sendScroll(
            CGSize(width: 0, height: offset - contentView.bounds.origin.y),
            at: CGPoint(x: box.midX, y: box.midY),
            in: try #require(window)
        )
        try await Wait.until(
            "the view to stand at \(offset), now at \(contentView.bounds.origin.y)",
            notices: [
                Wait.Notice(
                    NSView.boundsDidChangeNotification,
                    of: contentView
                )
            ]
        ) {
            !live.value && contentView.bounds.origin.y == offset
        }
    }
}
