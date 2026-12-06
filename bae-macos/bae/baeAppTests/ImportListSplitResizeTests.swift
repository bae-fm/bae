import AppKit
import SwiftUI
import Testing

@testable import bae

/// The person drags the import window's edge, so the width of the list beside
/// its pane changes at each step. The split lays its two sides out from its
/// own bounds, so no step reaches SwiftUI: neither side's content is asked
/// for again, and the pane still follows the width.
@MainActor
@Suite("A live resize of the import list's split")
struct ImportListSplitResizeTests {
    /// How many times each side's content was asked for.
    @MainActor
    private final class Asked {
        var list = 0
        var pane = 0
        /// The width the pane's content has last been laid out at.
        var paneWidth: CGFloat = 0
    }

    /// An empty view that runs `count` when it is made.
    private static func ask(_ count: () -> Void) -> EmptyView {
        count()
        return EmptyView()
    }

    @Test("Resizing the split's width asks for neither side's content again")
    func resizeAsksForNothing() async throws {
        let asked = Asked()
        let widest: CGFloat = 1_200
        let size = NSSize(width: widest, height: 700)
        try await AppHostedWindow.with(
            ImportListSplit(paneFloor: 489) {
                Self.ask { asked.list += 1 }
                Color.red
            } pane: {
                Self.ask { asked.pane += 1 }
                Color.blue.onGeometryChange(for: CGFloat.self) {
                    $0.size.width
                } action: {
                    asked.paneWidth = $0
                }
            }
            .frame(width: widest, height: size.height, alignment: .topLeading),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let paneAtStart = asked.paneWidth
            #expect(asked.list > 0 && asked.pane > 0, "the split drew nothing")
            let list = asked.list
            let pane = asked.pane
            let start = window.frame
            for step in 1...30 {
                window.setFrame(
                    CGRect(
                        x: start.minX,
                        y: start.minY,
                        width: start.width - CGFloat(10 * step),
                        height: start.height
                    ),
                    display: true
                )
            }
            #expect(
                asked.paneWidth < paneAtStart,
                "the pane kept its width of \(paneAtStart)"
            )
            #expect(
                asked.list == list,
                "the list's content was asked for \(asked.list - list) times more"
            )
            #expect(
                asked.pane == pane,
                "the pane's content was asked for \(asked.pane - pane) times more"
            )
        }
    }
}
