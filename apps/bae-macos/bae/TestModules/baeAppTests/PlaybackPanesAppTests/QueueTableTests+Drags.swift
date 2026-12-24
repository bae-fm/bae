import AppKit
import BaeKit
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

extension QueueTableTests {
    /// A row dropped below another moves in the table, which holds it there
    /// until core's write returns, and core is asked for the slot it took.
    @MainActor
    @Test("a row dropped in its lane moves and is sent to core")
    func dropReorders() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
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
            let payload = try Self.startDrag(of: table, row: 1)
            let before = try Self.bodies(recorder)
            // The upper edge of the third entry's row (table row 3), where
            // the drop gap before it is.
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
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
            calls.releaseWrites()
        }
    }

    /// Playback takes the first entry of what's playing from while the third
    /// is dragged, and the drop above the first row moves the dragged entry.
    @MainActor
    @Test("a drop after playback advances moves the dragged entry")
    func aDropAfterPlaybackAdvancesMovesTheDraggedEntry() async throws {
        try await Self.withContextTable { table, host, context, calls, items in
            // A heading and four rows: the third entry is table row 3.
            let payload = try Self.startDrag(of: table, row: 3)
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            Self.drop(payload, on: table, at: table.rect(ofRow: 1).minY + 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[2].id, items[1].id, items[3].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            #expect(calls.reorders.all == ["\(items[2].id) context 0"])
            calls.releaseWrites()
        }
    }

    /// Below the next row is one row away from the dragged entry, and was two
    /// rows away before playback advanced.
    @MainActor
    @Test("a drop one row away after playback advances is no stay")
    func aDropOneRowAwayAfterPlaybackAdvancesIsNoStay() async throws {
        try await Self.withContextTable { table, host, context, calls, items in
            let payload = try Self.startDrag(of: table, row: 3)
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).maxY - 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[1].id, items[3].id, items[2].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            #expect(calls.reorders.all == ["\(items[2].id) context 2"])
            calls.releaseWrites()
        }
    }

    /// Core's new rows arrive before the write returns, and the moved entry
    /// shows once, where it was dropped.
    @MainActor
    @Test("a held move shows once in the new order")
    func aHeldMoveShowsOnceInTheNewOrder() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
        let items = Array(PreviewData.queueEntries.prefix(4))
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
            let payload = try Self.startDrag(of: table, row: 1)
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            lane.items = [items[1], items[0], items[2], items[3]]
            try await SnapshotTestSupport.settle(host)
            let moved = lane.items.map(\.id)
            #expect(table.numberOfRows == 5)
            #expect(try Self.shownEntries(of: table, rows: 1...4) == moved)
            calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 5)
            #expect(try Self.shownEntries(of: table, rows: 1...4) == moved)
        }
    }

    /// Playback takes the dragged entry itself before the drop, which shows
    /// it where it was dropped until core answers.
    @MainActor
    @Test("a dropped entry that left its lane shows until the write returns")
    func aDroppedEntryThatLeftItsLane() async throws {
        try await Self.withContextTable { table, host, context, calls, items in
            let payload = try Self.startDrag(of: table, row: 1)
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            // Above the last row.
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 5)
            #expect(
                try Self.shownEntries(of: table, rows: 1...4) == [
                    items[1].id, items[0].id, items[2].id, items[3].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3)
                    == context.items.map(\.id)
            )
        }
    }

    /// Hosts the table of a queue with four entries of what's playing from and
    /// none up next, once it has settled.
    @MainActor
    static func withContextTable(
        _ test:
            @MainActor (
                _ table: QueueNSTableView,
                _ host: NSView,
                _ context: Lane,
                _ calls: Calls,
                _ items: [BridgeQueueEntry]
            ) async throws -> Void
    ) async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(4))
        let context = Lane(items)
        try await AppHostedWindow.with(
            LaneTable(
                lane: Lane([]),
                context: context,
                calls: calls,
                recorder: MotionRecorder()
            ),
            in: .stores,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            try await test(table, host, context, calls, items)
        }
    }
}
