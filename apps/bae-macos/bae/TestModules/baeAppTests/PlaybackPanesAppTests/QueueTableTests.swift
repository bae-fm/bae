import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("The queue's table")
struct QueueTableTests {
    /// A removed row leaves the table at once, with the table's own removal,
    /// and core is asked to remove it. When the write returns and the lane
    /// still has the entry, the row is back.
    @MainActor
    @Test(
        "a removed row leaves the table and is sent to core",
        AppHost.foreground
    )
    func removeLeavesAtOnce() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let items = Array(PreviewData.queueEntries.prefix(3))
        try await AppHostedWindow.with(
            Self.table(items, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            // A heading and three rows.
            #expect(table.numberOfRows == 4)
            // Right-click the last row: its menu opens in a panel of its own,
            // and a line is picked as VoiceOver picks it.
            let rect = table.rect(ofRow: 3)
            let point = table.convert(
                NSPoint(x: rect.midX, y: rect.midY),
                to: nil
            )
            let before = try Self.bodies(recorder)
            try openContextMenu(at: point, in: host)
            let element = try #require(
                menuItem(titled: String(localized: "Remove from queue")),
                "the row's menu has Remove from queue"
            )
            #expect(element.accessibilityPerformPress())

            try await Wait.until { !calls.removals.all.isEmpty }
            #expect(calls.removals.all == [items[2].id])
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 3)
            // The table removes the row on its own layer: no row's body runs
            // again, and no heading's.
            #expect(try Self.bodies(recorder) == before)
            calls.releaseRemovals()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
        }
    }

    /// The context lane counts the whole rest of the library, so opening the
    /// pane must not mount, and must not hold places for, rows thousands of
    /// slots below the viewport: each row the table shows makes the list read
    /// the rows around it.
    @MainActor
    @Test("only rows near the viewport ask the list to read around them")
    func holdsOnlyNearTheViewport() async throws {
        let holds = HoldRecorder()
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let context = QueueLane(
            id: .context,
            title: nil,
            shuffled: false,
            count: 5_000,
            itemAt: { _ in nil },
            loadEpoch: nil,
            holdRow: { holds.record($0) },
            onClear: {},
            onSetShuffle: nil
        )
        try await AppHostedWindow.with(
            Self.table([], context: context, calls: calls, recorder: recorder),
            in: .stores,
            size: NSSize(width: 420, height: 565)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // 565 points of 62-point rows are about nine rows; 600 leaves
            // room for the rows the table prepares past the viewport while
            // still failing a mount of the whole lane.
            #expect(!holds.holds.isEmpty)
            #expect(holds.holds.allSatisfy { $0 < 600 })
        }
    }

    /// A heading wraps in a narrow table and takes one line in a wide one, so
    /// its row is as tall as the heading at the table's current width.
    @MainActor
    @Test("a heading's row is measured again when the table's width changes")
    func headingsFollowTheWidth() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let context = QueueLane(
            id: .context,
            title: "Playing from · Blue Room Sessions at the Glass Harbor",
            shuffled: false,
            count: 1,
            itemAt: { _ in nil },
            loadEpoch: nil,
            holdRow: nil,
            onClear: {},
            onSetShuffle: nil
        )
        let width = Width(Self.size.width)
        try await AppHostedWindow.with(
            Sized(
                width: width,
                content: Self.table(
                    [],
                    context: context,
                    calls: calls,
                    recorder: recorder
                )
            ),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            // The manual lane's heading.
            let wide = table.rect(ofRow: 0).height

            width.value = 60
            try await SnapshotTestSupport.settle(host)
            #expect(table.rect(ofRow: 0).height > wide)

            width.value = Self.size.width
            try await SnapshotTestSupport.settle(host)
            #expect(table.rect(ofRow: 0).height == wide)
        }
    }

    /// A row dropped below another moves in the table, which holds it there
    /// until core's write returns, and core is asked for the slot it took.
    @MainActor
    @Test("a row dropped in its lane moves and is sent to core")
    func dropReorders() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let items = Array(PreviewData.queueEntries.prefix(4))
        try await AppHostedWindow.with(
            Self.table(items, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            // The pointer is over the upper edge of the third entry's row
            // (table row 3), where the drop gap before it is.
            let edge = table.convert(
                NSPoint(x: 100, y: table.rect(ofRow: 3).minY + 2),
                to: nil
            )
            let drag = FakeDrag(
                lane: "manual",
                entryId: items[0].id,
                trackId: items[0].track.trackId,
                from: 0,
                at: edge
            )
            let before = try Self.bodies(recorder)
            // The table's own drag destination takes the drag, as AppKit
            // hands it over: it asks the controller where the row may drop.
            #expect(table.draggingEntered(drag) == .move)
            #expect(table.draggingUpdated(drag) == .move)
            #expect(table.performDragOperation(drag))
            // The table shows the move before core's write returns: the
            // second entry is under the heading, the first one below it.
            #expect(
                try Self.shownEntries(of: table, rows: 1...4) == [
                    items[1].id, items[0].id, items[2].id, items[3].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            #expect(calls.reorders.all == ["\(items[0].id) manual 1"])
            try await SnapshotTestSupport.settle(host)
            // The table moves the row on its own layer: no row's body runs
            // again.
            #expect(try Self.bodies(recorder) == before)
        }
    }

    /// One answer of core that drops two entries leaves the other rows in
    /// the table, and no row that stays goes away.
    @MainActor
    @Test("two rows removed at once are the two rows that leave")
    func removesSeveralRows() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let items = Array(PreviewData.queueEntries.prefix(5))
        let lane = Lane(items)
        try await AppHostedWindow.with(
            LaneTable(lane: lane, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            #expect(table.numberOfRows == 6)
            lane.items = [items[0], items[2], items[4]]
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[0].id, items[2].id, items[4].id,
                ]
            )
        }
    }

    /// While a removal has not returned, the rows' places are not core's, so
    /// a row does not start a drag: the drag pasteboard stays empty.
    @MainActor
    @Test(
        "a row does not drag while a removal is pending",
        AppHost.foreground
    )
    func noDragDuringRemoval() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let items = Array(PreviewData.queueEntries.prefix(3))
        try await AppHostedWindow.with(
            Self.table(items, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            let dragPasteboard = NSPasteboard(name: .drag)
            // Remove the first entry and hold its write, then drag the
            // second, which is table row 1 now.
            let rect = table.rect(ofRow: 1)
            try openContextMenu(
                at: table.convert(NSPoint(x: 100, y: rect.midY), to: nil),
                in: host
            )
            let element = try #require(
                menuItem(titled: String(localized: "Remove from queue"))
            )
            #expect(element.accessibilityPerformPress())
            try await Wait.until { !calls.removals.all.isEmpty }
            try await SnapshotTestSupport.settle(host)
            let shownBefore = try Self.shownEntries(of: table, rows: 1...2)
            #expect(shownBefore == [items[1].id, items[2].id])
            let before = try Self.bodies(recorder)
            dragPasteboard.clearContents()
            try Self.beginDrag(of: table, row: 1)
            #expect(dragPasteboard.string(forType: .queueEntry) == nil)
            try await SnapshotTestSupport.settle(host)
            // The refused drag changes nothing on screen: the rows still
            // show the remaining entries in place, and no body ran again.
            #expect(
                try Self.shownEntries(of: table, rows: 1...2) == shownBefore
            )
            #expect(try Self.bodies(recorder) == before)
            calls.releaseRemovals()
        }
    }
}
