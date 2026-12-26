import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport

extension QueueTableTests {
    /// A row dropped below another moves in the table, which holds it there
    /// until core's write returns, and core is asked to put it between the
    /// rows beside it.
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
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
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
            let gap = BridgeQueueGap.between(
                above: items[1].id,
                below: items[2].id
            )
            #expect(calls.reorders.all == ["\(items[0].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            // The table moves the row on its own layer: no row's body runs
            // again.
            #expect(try Self.bodies(recorder) == before)
            try await calls.releaseWrites()
        }
    }

    /// The line shows above the row under the pointer while the pointer is
    /// above the row's middle, and below the row otherwise.
    @MainActor
    @Test("the drop line changes at a row's middle")
    func theDropLineChangesAtARowsMiddle() async throws {
        let manual = Lane(Array(PreviewData.queueEntries.prefix(3)))
        try await Self.withLaneTable(manual: manual, calls: Calls()) {
            table,
            _,
            _ in
            let row = table.rect(ofRow: 2)
            let trackId = PreviewData.queueEntries[3].track.trackId
            @MainActor
            func lineY(atShare share: CGFloat) throws -> CGFloat {
                let drag = Self.trackDrag(
                    [trackId],
                    over: table,
                    at: row.minY + row.height * share
                )
                #expect(table.draggingUpdated(drag) == .copy)
                return try #require(Self.insertionLine(of: table)).frame.midY
            }
            let upper = try lineY(atShare: 0.4)
            #expect(upper == row.minY)
            let lower = try lineY(atShare: 0.6)
            #expect(lower == row.maxY)
        }
    }

    /// The upcoming list can have new rows before the table takes them, and
    /// the drag is of the entry that the pressed row shows.
    @MainActor
    @Test("a drag before the table takes new rows drags the shown entry")
    func aDragBeforeTheTableTakesNewRows() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            recorder,
            items in
            context.items.removeFirst()
            // A heading and four rows: the second entry is table row 2.
            let payload = try #require(
                try Self.startDrag(of: table, row: 2)
            )
            try await SnapshotTestSupport.settle(host)
            let before = try Self.bodies(recorder)
            // Above the last row.
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[2].id, items[1].id, items[3].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: items[2].id,
                below: items[3].id
            )
            #expect(calls.reorders.all == ["\(items[1].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.bodies(recorder) == before)
            try await calls.releaseWrites()
        }
    }

    /// Playback takes the first entry of what's playing from just before the
    /// drop, and the table holds the rows it showed until the write returns.
    @MainActor
    @Test("a drop after the lane changed shows each row's track")
    func aDropAfterTheLaneChangedShowsEachRowsTrack() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            recorder,
            items in
            // A heading and four rows: the third entry is table row 3.
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            let before = try Self.bodies(recorder)
            context.items.removeFirst()
            // Above the second row.
            Self.drop(payload, on: table, at: table.rect(ofRow: 2).minY + 2)
            let held = [items[0].id, items[2].id, items[1].id, items[3].id]
            #expect(try Self.shownEntries(of: table, rows: 1...4) == held)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: items[0].id,
                below: items[1].id
            )
            #expect(calls.reorders.all == ["\(items[2].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 5)
            #expect(try Self.shownEntries(of: table, rows: 1...4) == held)
            #expect(try Self.bodies(recorder) == before)
            try await calls.releaseWrites()
        }
    }

    /// Playback takes the first entry of what's playing from while the third
    /// is dragged, and the drop above the first row moves the dragged entry.
    @MainActor
    @Test("a drop after playback advances moves the dragged entry")
    func aDropAfterPlaybackAdvancesMovesTheDraggedEntry() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            recorder,
            items in
            // A heading and four rows: the third entry is table row 3.
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            let before = try Self.bodies(recorder)
            Self.drop(payload, on: table, at: table.rect(ofRow: 1).minY + 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[2].id, items[1].id, items[3].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.above(entryId: items[1].id)
            #expect(calls.reorders.all == ["\(items[2].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.bodies(recorder) == before)
            try await calls.releaseWrites()
        }
    }

    /// Below the next row is one row away from the dragged entry, and was two
    /// rows away before playback advanced.
    @MainActor
    @Test("a drop one row away after playback advances is no stay")
    func aDropOneRowAwayAfterPlaybackAdvancesIsNoStay() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            recorder,
            items in
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            let before = try Self.bodies(recorder)
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).maxY - 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[1].id, items[3].id, items[2].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.below(entryId: items[3].id)
            #expect(calls.reorders.all == ["\(items[2].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.bodies(recorder) == before)
            try await calls.releaseWrites()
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
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            let before = try Self.bodies(recorder)
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: items[1].id,
                below: items[2].id
            )
            #expect(calls.reorders.all == ["\(items[0].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.bodies(recorder) == before)
            lane.items = [items[1], items[0], items[2], items[3]]
            try await SnapshotTestSupport.settle(host)
            let moved = lane.items.map(\.id)
            #expect(table.numberOfRows == 5)
            #expect(try Self.shownEntries(of: table, rows: 1...4) == moved)
            // The held rows stay as drawn until the write returns.
            #expect(try Self.bodies(recorder) == before)
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 5)
            #expect(try Self.shownEntries(of: table, rows: 1...4) == moved)
            // The rows show the same entries in the same places, though the
            // two moved ones now read other places of the lane.
            #expect(try Self.bodies(recorder) == before)
        }
    }

    /// A row removed while a move waits for core leaves at once, and stays
    /// away once its removal returns, while the move is still out. A row the
    /// list had not read at the drop stays a placeholder beside it.
    @MainActor
    @Test("a row removed during a move stays away", AppHost.foreground)
    func aRowRemovedDuringAMoveStaysAway() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(4))
        let context = Lane(items)
        context.unread = [3]
        try await Self.withLaneTable(
            manual: Lane([]),
            context: context,
            calls: calls
        ) { table, host, recorder in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)
            let before = try Self.bodies(recorder)

            // The third entry's row, between the moved rows and the unread one.
            try removeFromQueue(row: 3, of: table, in: host)
            try await Wait.until { !calls.removals.all.isEmpty }
            #expect(calls.removals.all == [items[2].id])
            try await SnapshotTestSupport.settle(host)
            let left = [items[1].id, items[0].id]
            #expect(table.numberOfRows == 4)
            #expect(try Self.shownEntries(of: table, rows: 1...2) == left)
            #expect(Self.isPlaceholder(table, row: 3))

            // The list reads the fourth entry, then core's rows arrive without
            // the third, and the removal returns.
            context.unread = []
            try await SnapshotTestSupport.settle(host)
            context.items = [items[1], items[0], items[3]]
            try await SnapshotTestSupport.settle(host)
            await calls.removalWrites.open()
            // The move's command is the one still out.
            try await Wait.until { calls.commands.value == 1 }
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(try Self.shownEntries(of: table, rows: 1...2) == left)
            #expect(Self.isPlaceholder(table, row: 3))
            // The table removes the row on its own layer: no row's body runs
            // again, and no heading's.
            #expect(try Self.bodies(recorder) == before)

            await calls.reorderWrites.open()
            try await Wait.until { calls.commands.value == 0 }
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3)
                    == context.items.map(\.id)
            )
        }
    }

    /// Playback takes the dragged entry itself before the drop, which the
    /// table still shows at the gap until the write returns; core answers
    /// whether the entry still moves.
    @MainActor
    @Test("a drop of an entry that left its lane shows until the write returns")
    func aDroppedEntryThatLeftItsLane() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            _,
            items in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            // Above the last row.
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: items[2].id,
                below: items[3].id
            )
            #expect(calls.reorders.all == ["\(items[0].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 5)
            #expect(
                try Self.shownEntries(of: table, rows: 1...4) == [
                    items[1].id, items[2].id, items[0].id, items[3].id,
                ]
            )
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3)
                    == context.items.map(\.id)
            )
        }
    }

    /// A long drag scrolls the dragged row's old place out of the window that
    /// the lane's list reads. The table adds the entry at the gap, and the
    /// old place stays a placeholder until the write returns.
    @MainActor
    @Test("a held move keeps a placeholder at an unread old place")
    func aHeldMoveOfAnUnreadRow() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            _,
            items in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            context.unread = [0]
            try await SnapshotTestSupport.settle(host)
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: items[1].id,
                below: items[2].id
            )
            #expect(calls.reorders.all == ["\(items[0].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            // The heading, the placeholder, then the rows with the move made.
            #expect(table.numberOfRows == 6)
            #expect(
                try Self.shownEntries(of: table, rows: 2...5) == [
                    items[1].id, items[0].id, items[2].id, items[3].id,
                ]
            )
            try await calls.releaseWrites()
        }
    }

    /// A gap whose rows on both sides are unread names no entry, so the drop
    /// sends nothing.
    @MainActor
    @Test("a drop between two unread rows sends nothing")
    func aDropBetweenUnreadRows() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            _,
            items in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            context.unread = [2, 3]
            try await SnapshotTestSupport.settle(host)
            // Between the third row and the fourth.
            let drag = Self.queueDrag(
                payload: payload,
                at: table.convert(
                    NSPoint(x: 100, y: table.rect(ofRow: 4).minY + 2),
                    to: nil
                )
            )
            #expect(table.draggingEntered(drag) == .move)
            #expect(table.draggingUpdated(drag) == .move)
            #expect(!table.performDragOperation(drag))
            try await SnapshotTestSupport.settle(host)
            #expect(calls.reorders.all.isEmpty)
            #expect(
                try Self.shownEntries(of: table, rows: 1...2)
                    == [items[0].id, items[1].id]
            )
        }
    }

    /// A long drag leaves the dragged row and the one above it unread, and
    /// playback takes that one. The drop between the third and the fourth
    /// entry names those two.
    @MainActor
    @Test("a drop names its gap after playback takes a row by an unread one")
    func aDropNamesItsGapAfterPlaybackTakesARow() async throws {
        try await Self.withContextTable {
            table,
            host,
            context,
            calls,
            _,
            items in
            // A heading and four rows: the second entry is table row 2.
            let payload = try #require(
                try Self.startDrag(of: table, row: 2)
            )
            context.unread = [0, 1]
            try await SnapshotTestSupport.settle(host)
            context.unread = [0]
            context.items.removeFirst()
            try await SnapshotTestSupport.settle(host)
            // Between the third entry and the fourth.
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.between(
                above: items[2].id,
                below: items[3].id
            )
            #expect(calls.reorders.all == ["\(items[1].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            // The third and fourth entries both still show while the write is
            // out.
            let rows = table.numberOfRows
            #expect(
                try Self.shownEntries(of: table, rows: (rows - 3)...(rows - 1))
                    == [items[2].id, items[1].id, items[3].id]
            )
            try await calls.releaseWrites()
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
                _ recorder: MotionRecorder,
                _ items: [BridgeQueueEntry]
            ) async throws -> Void
    ) async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(4))
        let context = Lane(items)
        try await withLaneTable(
            manual: Lane([]),
            context: context,
            calls: calls
        ) { table, host, recorder in
            try await test(table, host, context, calls, recorder, items)
        }
    }
}

extension QueueTableTests {
    /// The gaps above and below the dragged row are its own place, so no line
    /// shows there and a drop on either sends no move.
    @MainActor
    @Test("a drop beside its own place sends nothing")
    func aDropBesideItsOwnPlaceSendsNothing() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(3))
        try await Self.withLaneTable(manual: Lane(items), calls: calls) {
            table,
            host,
            _ in
            // A heading and three rows: the second entry is table row 2.
            let payload = try #require(
                try Self.startDrag(of: table, row: 2)
            )
            let above = Self.queueDrag(
                payload: payload,
                at: Self.point(in: table, at: table.rect(ofRow: 2).minY + 2)
            )
            #expect(!Self.offer(above, to: table, as: .move))
            let below = Self.queueDrag(
                payload: payload,
                at: Self.point(in: table, at: table.rect(ofRow: 3).minY + 2)
            )
            #expect(table.draggingEntered(below) == .move)
            #expect(Self.insertionLine(of: table) == nil)
            #expect(!table.performDragOperation(below))
            try await SnapshotTestSupport.settle(host)
            #expect(calls.reorders.all.isEmpty)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3)
                    == items.map(\.id)
            )
        }
    }

    /// The lane shrinks under the drag, and a drop past its end shows the
    /// dragged row there until the write returns.
    @MainActor
    @Test("a drop past the end of a shrunk lane shows the dragged row")
    func aDropPastTheEndOfAShrunkLaneShowsTheDraggedRow() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(3))
        let manual = Lane(items)
        try await Self.withLaneTable(manual: manual, calls: calls) {
            table,
            host,
            _ in
            // A heading and three rows: the third entry is table row 3.
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            manual.items = [items[0]]
            try await SnapshotTestSupport.settle(host)
            // Below the only row left.
            Self.drop(payload, on: table, at: table.rect(ofRow: 1).maxY - 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.below(entryId: items[0].id)
            #expect(calls.reorders.all == ["\(items[2].id) \(gap)"])
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 3)
            #expect(
                try Self.shownEntries(of: table, rows: 1...2) == [
                    items[0].id, items[2].id,
                ]
            )
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...1) == [items[0].id]
            )
        }
    }

    /// Core refuses the move, so the row goes back where it was and the app
    /// says why.
    @MainActor
    @Test(
        "a refused move puts the row back and says why",
        AppHost.foreground
    )
    func aRefusedMovePutsTheRowBack() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .database,
            detail: "Test move refusal"
        )
        let items = Array(PreviewData.queueEntries.prefix(3))
        try await PlaybackInteractionWindow.open(
            upNext: items,
            pane: .queue
        ) { playback, run, line in
            // The harness's window takes the app's alert as the main window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                let table = try #require(
                    run.window.contentView?
                        .firstDescendant(ofType: QueueNSTableView.self)
                )
                playback.reorderRefusal = refusal
                line.hold(call: "reorderEntry")
                let payload = try #require(
                    try Self.startDrag(of: table, row: 1)
                )
                Self.drop(
                    payload,
                    on: table,
                    at: table.rect(ofRow: 3).minY + 2
                )
                #expect(
                    try Self.shownEntries(of: table, rows: 1...3) == [
                        items[1].id, items[0].id, items[2].id,
                    ]
                )
                try await run.settled("core to receive the move") {
                    !run.calls("reorderEntry").isEmpty
                }
                #expect(line.handOnHeld(call: "reorderEntry"))
                try await run.settled("the alert to show") {
                    run.window.attachedSheet != nil
                }
                #expect(
                    try Self.shownEntries(of: table, rows: 1...3)
                        == items.map(\.id)
                )
                try await run.closeAlert(
                    saying: try #require(DisplayError(refusal)).line
                )
            }
        }
    }

    /// Two entries of one track are two rows, and the dragged one moves.
    @MainActor
    @Test("a track queued twice moves by its own entry")
    func aTrackQueuedTwiceMovesByItsOwnEntry() async throws {
        let calls = Calls()
        var items = Array(PreviewData.queueEntries.prefix(2))
        items.append(
            BridgeQueueEntry(entryId: "e-01 again", track: items[0].track)
        )
        try await Self.withLaneTable(manual: Lane(items), calls: calls) {
            table,
            _,
            _ in
            // A heading and three rows: the third entry is table row 3.
            let payload = try #require(
                try Self.startDrag(of: table, row: 3)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 1).minY + 2)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[2].id, items[0].id, items[1].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            let gap = BridgeQueueGap.above(entryId: items[0].id)
            #expect(calls.reorders.all == ["\(items[2].id) \(gap)"])
            try await calls.releaseWrites()
        }
    }

    /// Core takes a row while the move is out: the lane keeps the rows as the
    /// drop left them until the move returns.
    @MainActor
    @Test("rows that change during a move show when it returns")
    func rowsThatChangeDuringAMoveShowWhenItReturns() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(4))
        let manual = Lane(items)
        try await Self.withLaneTable(manual: manual, calls: calls) {
            table,
            host,
            _ in
            let payload = try #require(
                try Self.startDrag(of: table, row: 1)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            manual.items = [items[0], items[2], items[3]]
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 5)
            #expect(
                try Self.shownEntries(of: table, rows: 1...4) == [
                    items[1].id, items[0].id, items[2].id, items[3].id,
                ]
            )
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3)
                    == manual.items.map(\.id)
            )
        }
    }
}
