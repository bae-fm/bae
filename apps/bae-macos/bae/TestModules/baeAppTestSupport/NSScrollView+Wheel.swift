import AppKit
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

extension NSScrollView {
    /// The wheel turns this scroll view until it stands at `offset`. SwiftUI
    /// takes a wheel's scroll as the person's own, and after a scroll by the
    /// clip view alone it may go back to where the view was declared as the
    /// content changes.
    @MainActor
    func wheel(to offset: CGFloat) async throws {
        let box = convert(bounds, to: nil)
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
            contentView.bounds.origin.y == offset
        }
    }
}
