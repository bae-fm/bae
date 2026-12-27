import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The drops that put tracks in Up next: a row of Playing from, and tracks
/// dragged from elsewhere in bae.
extension QueueTableTests {
    /// The row stays in Playing from, and its track goes into Up next at the
    /// gap.
    @MainActor
    @Test("a Playing from row dropped on Up next adds its track")
    func aPlayingFromRowDroppedOnUpNextAddsItsTrack() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(4))
        let manual = Lane(Array(items.prefix(2)))
        try await Self.withLaneTable(
            manual: manual,
            context: Lane(Array(items.suffix(2))),
            calls: calls
        ) { table, host, _ in
            // Each lane is a heading and two rows: the first entry of Playing
            // from is table row 4.
            let payload = try #require(
                try Self.startDrag(of: table, row: 4)
            )
            Self.drop(
                payload,
                on: table,
                at: table.rect(ofRow: 2).minY + 2,
                as: .copy
            )
            #expect(calls.inserts.all == ["\([items[2].track.trackId]) 1"])
            // Core's added entry has an id of its own.
            let added = BridgeQueueEntry(
                entryId: "added",
                track: items[2].track
            )
            manual.items = [items[0], added, items[1]]
            try await SnapshotTestSupport.settle(host)
            #expect(calls.reorders.all.isEmpty)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3)
                    == manual.items.map(\.id)
            )
            #expect(
                try Self.shownEntries(of: table, rows: 5...6) == [
                    items[2].id, items[3].id,
                ]
            )
        }
    }

    /// The removed entry is gone from the rows, so the gap the line shows is
    /// counted among the rows left.
    @MainActor
    @Test(
        "tracks dropped below a removed row go where the line shows",
        AppHost.foreground
    )
    func tracksDroppedBelowARemovedRowGoWhereTheLineShows() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(3))
        let added = Array(PreviewData.queueEntries[3...4])
        let trackIds = added.map(\.track.trackId)
        let manual = Lane(items)
        try await Self.withLaneTable(manual: manual, calls: calls) {
            table,
            host,
            _ in
            try removeFromQueue(row: 1, of: table, in: host)
            try await Wait.until { !calls.removals.all.isEmpty }
            try await SnapshotTestSupport.settle(host)
            // A heading and the two rows left: the gap above the second.
            let gap = table.rect(ofRow: 2).minY
            let drag = Self.trackDrag(trackIds, over: table, at: gap + 2)
            #expect(table.draggingEntered(drag) == .copy)
            let line = try #require(Self.insertionLine(of: table))
            #expect(line.frame.midY == gap)
            #expect(table.performDragOperation(drag))
            #expect(calls.inserts.all == ["\(trackIds) 1"])
            // Core's rows have the tracks and no removed entry.
            manual.items = [items[1]] + added + [items[2]]
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(
                try Self.shownEntries(of: table, rows: 1...4)
                    == manual.items.map(\.id)
            )
        }
    }

    /// A queue with nothing to play next shows no table, and its message
    /// takes the tracks.
    @MainActor
    @Test(
        "tracks from elsewhere go into an empty queue",
        AppHost.foreground
    )
    func tracksFromElsewhereGoIntoAnEmptyQueue() async throws {
        let tracks = (0..<2).map { PlaybackInteractionWindow.queueTrack($0) }
        let trackIds = tracks.map(\.trackId)
        try await PlaybackInteractionWindow.openWithGrid(
            pane: .queue,
            albumTrackIds: trackIds,
            // The badge's time stands still, so its going is no part of the
            // drop's work.
            debounceClock: ManualClock()
        ) { run, _ in
            let message = try run.textFrame("Queue is empty")
            let drag = FakeDrag(
                payloads: trackIds,
                type: .string,
                operations: [.copy, .generic],
                at: run.inWindow(message.center)
            )
            let entries = tracks.enumerated()
                .map { BridgeQueueEntry(entryId: "m\($0)", track: $1) }
            let over = try await run.overBudget(
                .queueAndPlaylists(.dropTracksOnEmptyQueue)
            ) {
                try drag.drop(in: run.window)
                try await run.settled("core to receive the tracks") {
                    !run.calls("insertInQueue").isEmpty
                }
                let playback = run.handle.fakePlayback
                playback.upNext.owe(entries)
                playback.queueStatus.owe(
                    PlaybackInteractionWindow.status(upNext: entries)
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(run.calls("insertInQueue") == ["\(trackIds), 0"])
            let table = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: QueueNSTableView.self)
            )
            #expect(
                try Self.shownEntries(of: table, rows: 1...2)
                    == entries.map(\.id)
            )
            #expect(try !run.lists("Queue is empty"))
        }
    }

    /// Tracks dropped between two rows of Up next go in there.
    @MainActor
    @Test("tracks from elsewhere go into Up next at the gap")
    func tracksFromElsewhereGoIntoUpNextAtTheGap() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(3))
        let added = Array(PreviewData.queueEntries[3...4])
        let trackIds = added.map(\.track.trackId)
        let manual = Lane(items)
        try await Self.withLaneTable(manual: manual, calls: calls) {
            table,
            host,
            _ in
            // A heading and three rows: the gap above the second entry.
            let drag = Self.trackDrag(
                trackIds,
                over: table,
                at: table.rect(ofRow: 2).minY + 2
            )
            #expect(Self.offer(drag, to: table, as: .copy))
            #expect(calls.inserts.all == ["\(trackIds) 1"])
            manual.items = [items[0]] + added + [items[1], items[2]]
            try await SnapshotTestSupport.settle(host)
            #expect(
                try Self.shownEntries(of: table, rows: 1...5)
                    == manual.items.map(\.id)
            )
        }
    }

    /// The rows of a lane whose move is out may not be the stored ones, so a
    /// place among them names no place in Up next.
    @MainActor
    @Test("Up next takes no dropped tracks during its move")
    func upNextTakesNoDroppedTracksDuringItsMove() async throws {
        let calls = Calls()
        let manual = Lane(Array(PreviewData.queueEntries.prefix(3)))
        try await Self.withLaneTable(manual: manual, calls: calls) {
            table,
            _,
            _ in
            try Self.moveFirstEntryDown(of: table)
            let drag = Self.trackDrag(
                [PreviewData.queueEntries[3].track.trackId],
                over: table,
                at: table.rect(ofRow: 2).minY + 2
            )
            #expect(!Self.offer(drag, to: table, as: []))
            #expect(Self.insertionLine(of: table) == nil)
            #expect(calls.inserts.all.isEmpty)
            try await calls.releaseWrites()
        }
    }

    @MainActor
    @Test("Up next takes no Playing from row during its move")
    func upNextTakesNoContextRowDuringItsMove() async throws {
        let calls = Calls()
        let items = Array(PreviewData.queueEntries.prefix(5))
        try await Self.withLaneTable(
            manual: Lane(Array(items.prefix(3))),
            context: Lane(Array(items.suffix(2))),
            calls: calls
        ) { table, _, _ in
            try Self.moveFirstEntryDown(of: table)
            // Under Up next's heading and three rows and the next heading,
            // the first entry of Playing from is table row 5.
            let payload = try #require(
                try Self.startDrag(of: table, row: 5)
            )
            let drag = Self.queueDrag(
                payload: payload,
                at: Self.point(in: table, at: table.rect(ofRow: 2).minY + 2)
            )
            #expect(!Self.offer(drag, to: table, as: []))
            #expect(Self.insertionLine(of: table) == nil)
            #expect(calls.inserts.all.isEmpty)
            try await calls.releaseWrites()
        }
    }

    /// Moves Up next's first entry below its second, with the move's write
    /// held.
    @MainActor
    private static func moveFirstEntryDown(of table: QueueNSTableView) throws {
        let payload = try #require(try startDrag(of: table, row: 1))
        drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
    }
}
