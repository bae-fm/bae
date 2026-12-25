import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ImportWindow
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person uses the import window in a language that reads from right to
/// left: the list stands at the right of the divider, and dragging the
/// divider left widens it.
@MainActor
@Suite("The import list's split from right to left")
struct ImportListSplitDirectionTests {
    /// What the list's content was laid out with.
    @MainActor
    private final class Read {
        var listWidth: CGFloat = 0
        var listDirection: LayoutDirection?
    }

    /// Fills its space and tells `read` what it was laid out with.
    private struct ReadingList: View {
        let read: Read

        @Environment(\.layoutDirection)
        private var layoutDirection

        var body: some View {
            Color.red
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.width
                } action: {
                    read.listWidth = $0
                }
                .onAppear { read.listDirection = layoutDirection }
        }
    }

    private static let size = NSSize(width: 1_200, height: 700)

    /// Runs `body` in a window over the split, from right to left, with the
    /// split and its grip.
    private static func open(
        _ body: (
            NSWindow, NSView, Read, ImportSplitNSView, ImportSplitGrip
        ) async throws -> Void
    ) async throws {
        let read = Read()
        try await AppHostedWindow.with(
            ImportListSplit(paneFloor: 489) {
                ReadingList(read: read)
            } pane: {
                Color.blue
            }
            .frame(width: size.width, height: size.height)
            .environment(\.layoutDirection, .rightToLeft),
            in: .mainWindow,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let split = try #require(
                host.firstDescendant(ofType: ImportSplitNSView.self)
            )
            let grip = try #require(
                split.firstDescendant(ofType: ImportSplitGrip.self)
            )
            try await body(window, host, read, split, grip)
        }
    }

    @Test("The list is at the right of the divider")
    func theListIsAtTheRight() async throws {
        try await Self.open { _, _, read, split, grip in
            let ideal = ImportSplitNSView.idealWidth
            let line = ThemeSpace.hairline
            #expect(
                abs(grip.frame.midX - (split.bounds.width - ideal - line / 2))
                    < 0.5,
                "the grip is at \(grip.frame)"
            )
            // The list, the hairline and the pane, in the order the split
            // adds them.
            let sides = split.subviews.compactMap {
                $0 as? NSHostingView<AnyView>
            }
            #expect(sides.count == 3)
            #expect(sides.first?.frame.maxX == split.bounds.width)
            #expect(sides.last?.frame.minX == 0)
            #expect(read.listWidth == ideal)
            #expect(read.listDirection == .rightToLeft)
        }
    }

    @Test("Dragging the divider left widens the list")
    func draggingTheDividerLeftWidensTheList() async throws {
        try await Self.open { window, host, read, _, _ in
            @MainActor
            func send(_ type: NSEvent.EventType, x: CGFloat) throws {
                try HostedInput.sendPointer(
                    type,
                    at: NSPoint(x: x, y: 100),
                    in: window
                )
            }
            try send(.leftMouseDown, x: 780)
            try send(.leftMouseDragged, x: 765)
            try await SnapshotTestSupport.settle(host)
            #expect(read.listWidth == ImportSplitNSView.idealWidth + 15)
            try send(.leftMouseDragged, x: 0)
            try await SnapshotTestSupport.settle(host)
            #expect(read.listWidth == ImportSplitNSView.ceilingWidth)
            try send(.leftMouseDragged, x: 1_200)
            try await SnapshotTestSupport.settle(host)
            #expect(read.listWidth == ImportSplitNSView.floorWidth)
            try send(.leftMouseUp, x: 1_200)
        }
    }
}
