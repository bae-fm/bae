import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport

/// The rows on screen as rows come or go above them.
extension QueueTableTests {
    /// Playback takes the first entry of what's playing from while the list is
    /// scrolled past it, and the rows on screen stay where they were.
    @MainActor
    @Test("a scrolled queue keeps its rows as playback takes the first")
    func aScrolledQueueKeepsItsRowsAsPlaybackTakesTheFirst() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            _ in
            // Part of the twentieth entry's row is above the screen.
            try Self.scroll(table, toRow: 20, offset: 20)
            try await SnapshotTestSupport.settle(host)
            let before = try Self.placedEntries(of: table)
            #expect(before.first == PlacedEntry(id: "entry-19", top: -20))

            context.items.removeFirst()
            context.moved = -1
            try await SnapshotTestSupport.settle(host)

            #expect(try Self.placedEntries(of: table) == before)
        }
    }

    /// The table has the list of what's playing from keep its top row while
    /// one of that list's entries is on top below the table's top, where rows
    /// that come above it would move it. The table keeps the other rows
    /// itself, and none at its top.
    @MainActor
    @Test("the queue has its list keep the top row while the table keeps one")
    func theQueueKeepsItsListsTopRowOnlyWhileItIsOnTop() async throws {
        try await Self.withKeptAnswers { table, host, kept in
            #expect(kept.all.last == false)

            // A heading, five Up Next entries, the heading of what's playing
            // from and its entries.
            try Self.scroll(table, toRow: 20, offset: 0)
            try await SnapshotTestSupport.settle(host)
            #expect(kept.all.last == true)

            try Self.scroll(table, toRow: 7, offset: 0)
            try await SnapshotTestSupport.settle(host)
            #expect(kept.all.last == true)

            try Self.scroll(table, toRow: 0, offset: -table.rect(ofRow: 0).minY)
            try await SnapshotTestSupport.settle(host)
            #expect(kept.all.last == false)
        }
    }

    /// Row 2 is an Up Next entry, and row 6 the heading of what's playing
    /// from: neither is an entry of that list.
    @MainActor
    @Test(
        "the queue has its list keep no top row under another row",
        arguments: [2, 6]
    )
    func theQueueHasItsListKeepNoTopRowUnderAnotherRow(
        row: Int
    ) async throws {
        try await Self.withKeptAnswers { table, host, kept in
            try Self.scroll(table, toRow: 20, offset: 0)
            try await SnapshotTestSupport.settle(host)
            #expect(kept.all.last == true)

            try Self.scroll(table, toRow: row, offset: 0)
            try await SnapshotTestSupport.settle(host)
            #expect(kept.all.last == false)
        }
    }

    /// Five Up Next entries above sixty of what's playing from, settled, with
    /// each answer the table gives that list of whether to keep its top row.
    @MainActor
    private static func withKeptAnswers(
        _ body:
            @MainActor (
                QueueNSTableView, HostedView<AnyView>, CallLog<Bool>
            ) async throws -> Void
    ) async throws {
        let kept = CallLog<Bool>()
        try await AppHostedWindow.with(
            table(
                numberedEntries(5, prefix: "u"),
                context: contextLane(Lane(numberedEntries(60))),
                calls: Calls(),
                recorder: MotionRecorder(),
                keep: { top in
                    // No move is out, so the table names a row on screen.
                    if case .onScreen(_, let isKept) = top {
                        kept.record(isKept)
                    }
                }
            ),
            in: .stores,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            try await body(table, host, kept)
        }
    }

    /// At its top the table stays there, so that rows that come above the
    /// first one show.
    @MainActor
    @Test("entries that come above a queue at its top show at the top")
    func entriesAboveAQueueAtItsTopShow() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
        let manual = Lane([])
        let entries = Self.numberedEntries(60)
        try await AppHostedWindow.with(
            LaneTable(
                lane: manual,
                context: Lane(Array(entries.dropFirst())),
                calls: calls,
                recorder: recorder
            ),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )

            manual.items = [entries[0]]
            try await SnapshotTestSupport.settle(host)

            #expect(table.visibleRect.minY == 0)
            #expect(
                try Self.placedEntries(of: table).first?.id == entries[0].id
            )
        }
    }

    /// A dragged entry that scrolled off the top drops into the screen, and
    /// core moves nothing: the entry goes back above the screen, and the rows
    /// on screen stay where they were.
    @MainActor
    @Test("a refused move of a row above the screen keeps the rows on screen")
    func aRefusedMoveOfARowAboveTheScreenKeepsTheRowsOnScreen() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            recorder in
            // A heading and the entries: the third entry is table row 3.
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            try Self.scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let before = try Self.placedEntries(of: table)
            #expect(before.first == PlacedEntry(id: "entry-40", top: 0))
            let bodies = try Self.bodies(recorder)

            // Between the entries 42 and 43.
            Self.drop(payload, on: table, at: table.rect(ofRow: 44).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: "entry-42",
                below: "entry-43"
            )
            #expect(calls.reorders.all == ["entry-2 \(gap)"])
            try await SnapshotTestSupport.settle(host)
            let dropped = try Self.placedEntries(of: table)
            #expect(dropped.first == before.first)
            #expect(
                dropped.prefix(5).map(\.id) == [
                    "entry-40", "entry-41", "entry-42", "entry-2", "entry-43",
                ]
            )
            // The dragged row comes into view from above the screen, so it
            // alone runs its body.
            let afterDrop = [bodies[0] + 1, bodies[1]]
            #expect(try Self.bodies(recorder) == afterDrop)

            // The write returns with the lane as it was.
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.placedEntries(of: table) == before)
            // The row that the drop pushed off the bottom comes back into
            // view, and it alone runs its body.
            #expect(
                try Self.bodies(recorder) == [afterDrop[0] + 1, afterDrop[1]]
            )
        }
    }

    /// A row dropped at the top of a scrolled queue shows where it was
    /// dropped, above the row that was on top.
    @MainActor
    @Test("a row dropped at the top of a scrolled queue shows there")
    func aRowDroppedAtTheTopOfAScrolledQueueShowsThere() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            recorder in
            try Self.scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            // The entry 43, four rows down the screen.
            let payload = try #require(
                try Self.startDrag(of: table, row: 44)
            )

            let bodies = try Self.bodies(recorder)

            Self.drop(payload, on: table, at: table.rect(ofRow: 41).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: "entry-39",
                below: "entry-40"
            )
            #expect(calls.reorders.all == ["entry-43 \(gap)"])
            try await SnapshotTestSupport.settle(host)

            let placed = try Self.placedEntries(of: table)
            #expect(placed.first == PlacedEntry(id: "entry-43", top: 0))
            #expect(placed.dropFirst().first?.id == "entry-40")
            // The table moves the row on its own layer: no row's body runs
            // again.
            #expect(try Self.bodies(recorder) == bodies)
            try await calls.releaseWrites()
        }
    }

    /// The person drags the entry just above the screen and drops it further
    /// down, and the rows above the drop stay where they were.
    @MainActor
    @Test("a row dragged from just above the screen keeps the rows on screen")
    func aRowDraggedFromJustAboveTheScreenKeepsTheRowsOnScreen() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            recorder in
            // A heading and the entries: the entry 8 is table row 9.
            try Self.scroll(table, toRow: 9, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let payload = try #require(
                try Self.startDrag(of: table, row: 9)
            )
            try Self.scroll(table, toRow: 10, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let before = try Self.placedEntries(of: table)
            #expect(before.first == PlacedEntry(id: "entry-9", top: 0))
            let bodies = try Self.bodies(recorder)

            // Between the entries 12 and 13.
            Self.drop(payload, on: table, at: table.rect(ofRow: 14).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: "entry-12",
                below: "entry-13"
            )
            #expect(calls.reorders.all == ["entry-8 \(gap)"])
            try await SnapshotTestSupport.settle(host)

            let placed = try Self.placedEntries(of: table)
            #expect(placed.first == before.first)
            #expect(
                placed.prefix(5).map(\.id) == [
                    "entry-9", "entry-10", "entry-11", "entry-12", "entry-8",
                ]
            )
            // The dragged row comes into view from above the screen, so it
            // alone runs its body.
            #expect(
                try Self.bodies(recorder) == [bodies[0] + 1, bodies[1]]
            )
            try await calls.releaseWrites()
        }
    }

    /// Playback takes the first entry under a drag of an entry that has
    /// scrolled off the top, and the drop still shows its move.
    @MainActor
    @Test("a drop shows its move after playback passes the row off screen")
    func aDropShowsItsMoveAfterPlaybackPassesTheRowOffScreen() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            recorder in
            // A heading and the entries: the third entry is table row 3.
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            try Self.scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            context.items.removeFirst()
            context.moved = -1
            try await SnapshotTestSupport.settle(host)
            let before = try Self.placedEntries(of: table)
            #expect(before.first == PlacedEntry(id: "entry-40", top: 0))
            let bodies = try Self.bodies(recorder)

            // Between the entries 43 and 44.
            Self.drop(payload, on: table, at: table.rect(ofRow: 44).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: "entry-43",
                below: "entry-44"
            )
            #expect(calls.reorders.all == ["entry-2 \(gap)"])
            try await SnapshotTestSupport.settle(host)
            let dropped = try Self.placedEntries(of: table)
            #expect(dropped.first == before.first)
            #expect(
                dropped.prefix(6).map(\.id) == [
                    "entry-40", "entry-41", "entry-42", "entry-43", "entry-2",
                    "entry-44",
                ]
            )
            // The dragged row comes into view from above the screen, so it
            // alone runs its body.
            let afterDrop = [bodies[0] + 1, bodies[1]]
            #expect(try Self.bodies(recorder) == afterDrop)

            // Core's rows arrive in the new order before its write returns.
            var order = context.items
            let moved = order.remove(at: 1)
            #expect(moved.id == "entry-2")
            order.insert(moved, at: 42)
            context.items = order
            context.moved = -2
            try await SnapshotTestSupport.settle(host)
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.placedEntries(of: table) == dropped)
            #expect(try Self.bodies(recorder) == afterDrop)
        }
    }

    /// The person scrolls past the drop while the write is out, with the
    /// pointer over a row: the move's return moves no row on screen and
    /// leaves Remove where it was.
    @MainActor
    @Test(
        "a move that returns after a scroll past the drop keeps the rows",
        AppHost.foreground
    )
    func aMoveThatReturnsAfterAScrollPastTheDropKeepsTheRowsAndTheHover()
        async throws
    {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            _ in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            context.items.swapAt(0, 1)
            try await SnapshotTestSupport.settle(host)
            try Self.scroll(table, toRow: 7, offset: 0)
            try await SnapshotTestSupport.settle(host)
            try Self.hover(row: 9, of: table)
            try await SnapshotTestSupport.settle(host)
            let window = try #require(table.window)
            let rows = try Self.placedEntries(of: table)
            let remove = try Self.removeButtons(in: window)
            #expect(remove.count == 1)

            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            #expect(try Self.placedEntries(of: table) == rows)
            #expect(try Self.removeButtons(in: window) == remove)
        }
    }

    /// Up next is above the screen, and a drop over what's playing from moves
    /// its entry to Up next's end, up there: the rows on screen stay.
    @MainActor
    @Test("an entry dropped past a lane above the screen keeps the rows")
    func anEntryDroppedPastALaneAboveTheScreenKeepsTheRows() async throws {
        let calls = Calls()
        let manual = Lane(Self.numberedEntries(20, prefix: "u"))
        let context = Lane(Self.numberedEntries(40, prefix: "c"))
        try await Self.withLaneTable(
            manual: manual,
            context: context,
            calls: calls
        ) { table, host, _ in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            // Past Up next's heading and twenty entries, and Playing from's
            // heading.
            try Self.scroll(table, toRow: 25, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let before = try Self.placedEntries(of: table)
            #expect(before.first == PlacedEntry(id: "c-3", top: 0))

            Self.drop(payload, on: table, at: table.rect(ofRow: 27).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.below(entryId: "u-19")
            #expect(calls.reorders.all == ["u-0 \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.placedEntries(of: table) == before)
            try await calls.releaseWrites()
        }
    }

    /// Core refuses a move to the top of a scrolled queue, and the dragged
    /// row goes back: the other rows stay where the drop left them.
    @MainActor
    @Test("a refused drop at the top leaves the other rows in place")
    func aRefusedDropAtTheTopLeavesTheOtherRowsInPlace() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            _ in
            try Self.scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let payload = try #require(
                try Self.startDrag(of: table, row: 44)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 41).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)

            // The write returns with the lane as it was.
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            #expect(
                try Self.placedEntries(of: table).prefix(2) == [
                    PlacedEntry(id: "entry-39", top: 0),
                    PlacedEntry(id: "entry-40", top: QueueRowMetrics.height),
                ]
            )
        }
    }

    /// The same in Up Next.
    @MainActor
    @Test(
        "a refused Up Next drop at the top leaves the other rows in place"
    )
    func aRefusedUpNextDropAtTheTopLeavesTheOtherRowsInPlace() async throws {
        let calls = Calls()
        let manual = Lane(Self.numberedEntries(60))
        try await Self.withLaneTable(
            manual: manual,
            calls: calls
        ) { table, host, _ in
            // The heading of Up Next is above its first entry.
            try Self.scroll(table, toRow: 10, offset: 0)
            try await SnapshotTestSupport.settle(host)
            // The entry 13, above the entry 10.
            let payload = try #require(
                try Self.startDrag(of: table, row: 14)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 11).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)

            // The write returns with the lane as it was.
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            #expect(
                try Self.placedEntries(of: table).prefix(2) == [
                    PlacedEntry(id: "entry-9", top: 0),
                    PlacedEntry(id: "entry-10", top: QueueRowMetrics.height),
                ]
            )
        }
    }

    /// While a move to the top is out, the dragged track is on top and the
    /// row the drop kept is under it. The rows' answer with the tracks that
    /// came above can be ahead of its count.
    @MainActor
    @Test(
        "a kept row under the top stays there as tracks come above",
        AppHost.foreground
    )
    func aKeptRowUnderTheTopStaysThereAsTracksComeAbove() async throws {
        let entries = Self.numberedEntries(60)
        // The entry 43 above the entry 40, which is on top.
        try await Self.withHeldMove(
            entries,
            scrolledTo: 41,
            dragging: 44,
            above: 41
        ) { table, playback, run in
            let before = try Array(Self.placedEntries(of: table).prefix(2))
            #expect(before.map(\.id) == ["entry-43", "entry-40"])

            let more = Self.numberedEntries(200, prefix: "added") + entries
            playback.oweUpcomingWindow(
                0..<more.count,
                of: more,
                topRowMovedBy: 200
            )
            try await run.settled()
            #expect(
                try Array(Self.placedEntries(of: table).prefix(2)) == before
            )

            playback.oweUpcomingCount(more.count)
            try await run.settled()
            #expect(
                try Array(Self.placedEntries(of: table).prefix(2)) == before
            )
        }
    }

    /// Far more tracks than the screen shows come above it while a move is
    /// out, and the list has yet to read the rows far from the screen.
    @MainActor
    @Test("tracks added above during a move leave the rows in place")
    func tracksAddedAboveDuringAMoveLeaveTheRowsInPlace() async throws {
        let calls = Calls()
        let context = Lane(Self.numberedEntries(60))
        try await Self.withContextQueue(context, calls: calls) {
            table,
            host,
            _ in
            try Self.scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            // The entry 42, between the entries 44 and 45.
            let payload = try #require(
                try Self.startDrag(of: table, row: 43)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 46).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)
            let dropped = try Self.placedEntries(of: table)

            var order = context.items
            order.insert(order.remove(at: 42), at: 44)
            context.unread = Set(0..<150)
            context.items =
                Self.numberedEntries(200, prefix: "added") + order
            context.moved = 200
            try await SnapshotTestSupport.settle(host)
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            #expect(try Self.placedEntries(of: table) == dropped)
        }
    }

    /// The table shows the rows as the drop left them, and reads them from
    /// where core has them by now.
    @MainActor
    @Test("a scroll during a move reports the rows where core has them")
    func aScrollDuringAMoveReportsTheRowsWhereCoreHasThem() async throws {
        let calls = Calls()
        let holds = HoldRecorder()
        let context = Lane(Self.numberedEntries(60))
        try await AppHostedWindow.with(
            LaneTable(
                lane: Lane([]),
                context: context,
                holds: holds,
                calls: calls,
                recorder: MotionRecorder()
            ),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            try Self.scroll(table, toRow: 21, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let payload = try #require(
                try Self.startDrag(of: table, row: 23)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 26).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }

            context.items =
                Self.numberedEntries(5, prefix: "added") + context.items
            context.moved = 5
            try await SnapshotTestSupport.settle(host)
            try Self.scroll(table, toRow: 22, offset: 0)
            try await SnapshotTestSupport.settle(host)

            // The rows are as the drop left them, and each entry's number was
            // its place then.
            let shown = try Self.placedEntries(of: table)
                .map {
                    try #require(Int($0.id.dropFirst("entry-".count))) + 5
                }
            try await Wait.until { holds.held == Set(shown) }
            try await calls.releaseWrites()
        }
    }

    /// A drop at the top moves the row that the table keeps down a place. A
    /// scroll up then brings a row on top that the move does not move.
    @MainActor
    @Test("a scroll up during a move keeps the rows in place at its return")
    func aScrollUpDuringAMoveKeepsTheRowsInPlaceAtItsReturn() async throws {
        try await Self.assertAScrollDuringAMoveLeavesTheRows(
            toRow: 40,
            naming: .onScreen(Self.entry40, kept: true)
        )
    }

    /// The same, with a scroll down past the place the dragged row was at.
    @MainActor
    @Test("a scroll down during a move keeps the rows in place at its return")
    func aScrollDownDuringAMoveKeepsTheRowsInPlaceAtItsReturn() async throws {
        try await Self.assertAScrollDuringAMoveLeavesTheRows(
            toRow: 47,
            naming: .offScreen(Self.entry40)
        )
    }

    /// More than a screen up, the rows on top are ones that core has not read.
    @MainActor
    @Test("a scroll past a screen during a move keeps the rows in place")
    func aScrollPastAScreenDuringAMoveKeepsTheRowsInPlace() async throws {
        try await Self.assertAScrollDuringAMoveLeavesTheRows(
            toRow: 29,
            unread: Set(0..<36),
            naming: .offScreen(Self.entry40)
        )
    }

    /// Entry 40's place as the table drew it before core moved it.
    private static let entry40 = DrawnListPlace(row: 40, movedSince: 0)

    /// Drops entry 43 above entry 40, which is on top, has core store the move
    /// while its write is out, scrolls to `row`, checks that the table then
    /// names `track` to its list, and that the write's return leaves the rows
    /// on screen where they are.
    @MainActor
    private static func assertAScrollDuringAMoveLeavesTheRows(
        toRow row: Int,
        unread: Set<Int> = [],
        naming track: QueueTopTrack
    ) async throws {
        let calls = Calls()
        let context = Lane(numberedEntries(60))
        context.unread = unread
        let named = CallLog<QueueTopTrack>()
        try await withContextQueue(
            context,
            calls: calls,
            keep: named.record
        ) { table, host, _ in
            try scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let payload = try #require(try startDrag(of: table, row: 44))
            drop(payload, on: table, at: table.rect(ofRow: 41).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)

            var order = context.items
            order.insert(order.remove(at: 43), at: 40)
            context.items = order
            // Core has moved entry 40, which the table keeps, a place down.
            context.moved = 1
            try await SnapshotTestSupport.settle(host)
            try scroll(table, toRow: row, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let before = try placedEntries(of: table)
            #expect(named.all.last == track)

            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            #expect(try placedEntries(of: table) == before)
        }
    }

    /// The list's rows can arrive before its count, which then says fewer
    /// rows than the list has read to.
    @MainActor
    @Test("queue rows ahead of their count move no row at the end")
    func queueRowsAheadOfTheirCountMoveNoRowAtTheEnd() async throws {
        let entries = Self.numberedEntries(60)
        try await PlaybackInteractionWindow.open(
            upcoming: entries,
            pane: .queue
        ) { playback, run, _ in
            let table = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: QueueNSTableView.self)
            )
            table.scrollRowToVisible(table.numberOfRows - 1)
            try await run.settled()
            let before = try Self.placedEntries(of: table)
            #expect(before.last?.id == "entry-59")

            let more = Self.numberedEntries(1, prefix: "added") + entries
            playback.oweUpcomingWindow(
                0..<more.count,
                of: more,
                topRowMovedBy: 1
            )
            try await run.settled()
            #expect(try Self.placedEntries(of: table) == before)

            playback.oweUpcomingCount(more.count)
            try await run.settled()
            #expect(try Self.placedEntries(of: table) == before)
        }
    }

    /// The row that a drop kept is the last one on screen while the move is
    /// out, and the list still reads a screen of rows from it.
    @MainActor
    @Test(
        "a kept row at the screen's end reports a screen of rows",
        AppHost.foreground
    )
    func aKeptRowAtTheScreensEndReportsAScreenOfRows() async throws {
        let entries = Self.numberedEntries(60)
        // The entry 43 above the entry 40, which is on top.
        try await Self.withHeldMove(
            entries,
            scrolledTo: 41,
            dragging: 44,
            above: 41
        ) { table, playback, run in
            var order = entries
            order.insert(order.remove(at: 43), at: 40)
            playback.oweUpcomingWindow(
                0..<order.count,
                of: order,
                topRowMovedBy: 1
            )
            try await run.settled()

            // The entry 40, which the drop kept, is the table's row 42.
            try Self.scroll(
                table,
                toRow: 42,
                offset: table.rect(ofRow: 42).height - table.visibleRect.height
            )
            try await run.settled()
            let shown = try Self.placedEntries(of: table)
            #expect(shown.last?.id == "entry-40")

            let report = try run.lastRowsOnScreen("upcomingView.setVisible")
            #expect(report.first == 41)
            #expect(report.last - report.first + 1 >= shown.count)
        }
    }

    /// Tracks come above while a move is out, and the person removes the row
    /// that the drop kept, the one row under the dragged one: core is told
    /// where it has the dragged row by now.
    @MainActor
    @Test(
        "a removed kept row reports its place with the tracks added above",
        AppHost.foreground
    )
    func aRemovedKeptRowReportsItsPlaceWithTheTracksAddedAbove() async throws {
        let entries = Self.numberedEntries(2)
        // The entry 1 above the entry 0, which the drop keeps.
        try await Self.withHeldMove(entries, dragging: 2, above: 1) {
            table,
            playback,
            run in
            let more = Self.numberedEntries(200, prefix: "added") + entries
            playback.oweUpcomingWindow(
                0..<more.count,
                of: more,
                topRowMovedBy: 200
            )
            playback.oweUpcomingCount(more.count)
            try await run.settled()

            try removeFromQueue(
                row: 2,
                of: table,
                in: try #require(run.window.contentView)
            )
            try await run.settled()
            #expect(
                try Self.placedEntries(of: table).map(\.id) == ["entry-1"]
            )
            // The entry 1 was at place 1 at the drop.
            #expect(
                try run.lastRowsOnScreen("upcomingView.setVisible").first == 201
            )
        }
    }

    /// Shows the queue with `upcoming` as what's playing from, over the app's
    /// own store, its row `top` on top when one is given. Drops its row `row`
    /// above its row `above` with the move's write held, checks that the table
    /// moves the row with no row's body running again, and runs `body` while
    /// the write is out.
    @MainActor
    private static func withHeldMove(
        _ upcoming: [BridgeQueueEntry],
        scrolledTo top: Int? = nil,
        dragging row: Int,
        above: Int,
        _ body:
            @MainActor (
                QueueNSTableView, FakePlayback, HarnessWindow
            ) async throws -> Void
    ) async throws {
        try await PlaybackInteractionWindow.open(
            upcoming: upcoming,
            pane: .queue
        ) { playback, run, line in
            // A drag starts in the window that the person works in.
            try await run.withKeyFocus {
                let table = try #require(
                    run.window.contentView?
                        .firstDescendant(ofType: QueueNSTableView.self)
                )
                if let top {
                    try scroll(table, toRow: top, offset: 0)
                    try await run.settled()
                }
                line.hold(call: "reorderEntry")
                let payload = try #require(try startDrag(of: table, row: row))
                let before = try bodies(run.viewWork)
                drop(payload, on: table, at: table.rect(ofRow: above).minY + 2)
                try await run.settled("core to receive the move") {
                    !run.calls("reorderEntry").isEmpty
                }
                try await run.settled()
                #expect(try bodies(run.viewWork) == before)

                try await body(table, playback, run)
                #expect(line.handOnHeld(call: "reorderEntry"))
            }
        }
    }

    /// Shows the queue with `context` as its only lane with entries, settled,
    /// and runs `body` with its table.
    @MainActor
    private static func withContextQueue(
        _ context: Lane,
        calls: Calls,
        keep: @escaping @MainActor (QueueTopTrack) -> Void = { _ in },
        _ body:
            @MainActor (
                QueueNSTableView, HostedView<AnyView>, MotionRecorder
            ) async throws -> Void
    ) async throws {
        try await withLaneTable(
            manual: Lane([]),
            context: context,
            calls: calls,
            keep: keep,
            body
        )
    }

    /// `count` entries of one track, `entry-0` on, or numbered so after
    /// `prefix`.
    static func numberedEntries(
        _ count: Int,
        prefix: String = "entry"
    ) -> [BridgeQueueEntry] {
        let track = PreviewData.queueEntries[0].track
        return (0..<count)
            .map {
                BridgeQueueEntry(entryId: "\(prefix)-\($0)", track: track)
            }
    }

    /// An entry on screen, and where its row's top stands in the view.
    struct PlacedEntry: Equatable {
        let id: String
        let top: CGFloat
    }

    /// The entries of the rows on screen, top to bottom, each where it
    /// stands.
    @MainActor
    static func placedEntries(of table: NSTableView) throws -> [PlacedEntry] {
        let clip = try #require(table.enclosingScrollView).contentView
        let range = table.rows(in: table.visibleRect)
        return try (range.location..<NSMaxRange(range))
            .compactMap { row in
                let cell = table.view(
                    atColumn: 0,
                    row: row,
                    makeIfNecessary: false
                )
                guard
                    case .entry(_, let item?)? = (cell as? QueueRowCell)?
                        .shown?
                        .content
                else { return nil }
                return PlacedEntry(
                    id: item.id,
                    top: table.rect(ofRow: row).minY - clip.bounds.minY
                )
            }
    }

    /// Scrolls the table's view until `offset` points of the row at `row` are
    /// above its top edge.
    @MainActor
    static func scroll(
        _ table: NSTableView,
        toRow row: Int,
        offset: CGFloat
    ) throws {
        let scrollView = try #require(table.enclosingScrollView)
        scrollView.contentView.scroll(
            to: NSPoint(x: 0, y: table.rect(ofRow: row).minY + offset)
        )
        scrollView.reflectScrolledClipView(scrollView.contentView)
    }
}
