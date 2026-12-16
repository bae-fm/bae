import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import PlaybackPanes
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Queue interactions", .serialized)
struct QueueInteractionTests {
    private typealias Fixture = PlaybackInteractionWindow
    private static let manual = entries(
        lane: "manual",
        titles: ["Queued One", "Queued Two", "Queued Three"]
    )
    private static let upcoming = entries(
        lane: "context",
        titles: ["Upcoming One", "Upcoming Two"]
    )

    private static func entries(lane: String, titles: [String])
        -> [BridgeQueueEntry]
    {
        titles.enumerated()
            .map { index, title in
                let id = "\(lane)-\(index)"
                return BridgeQueueEntry(
                    entryId: id,
                    track: Fixture.track(title, id: "track-\(id)")
                )
            }
    }

    @Test("Play in a queue row's menu shows that entry as now playing")
    func playQueuedEntryShowsItNowPlaying() async throws {
        let entry = Self.manual[0]
        try await Fixture.open(upNext: [entry], pane: .queue) { playback, run in
            let row = try queueRow(entry, in: run)
            try await run.checkPlaybackInteraction(
                .playQueuedEntry,
                calls: [RecordedCall("skipToEntry", entry.entryId)]
            ) {
                playback.oweNowPlaying(
                    entry.track,
                    playing: true,
                    volume: 0.25,
                    muted: false
                )
                playback.timeline.owe(Fixture.line(for: entry.track, at: 0))
                playback.queueStatus.owe(Fixture.status())
                playback.upNext.owe([])
            } perform: {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Play")
            } shows: { () async throws in
                #expect(try run.isPlaying(entry.track.display.title))
                #expect(try run.lists("Queue is empty"))
            }
        }
    }

    @Test("Remove from queue leaves the other entries in order")
    func removeQueuedEntryLeavesTheOtherEntries() async throws {
        let entry = Self.manual[1]
        let remaining = [Self.manual[0], Self.manual[2]]
        try await Fixture.open(upNext: Self.manual, pane: .queue) {
            playback,
            run in
            let row = try queueRow(entry, in: run)
            try await run.checkPlaybackInteraction(
                .removeQueuedEntry,
                calls: [RecordedCall("removeEntry", entry.entryId)]
            ) {
                playback.queueStatus.owe(Fixture.status(upNext: remaining))
                playback.upNext.owe(remaining)
            } perform: {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Remove from queue")
            } shows: { () async throws in
                #expect(
                    try titles(in: run, among: Self.manual)
                        == remaining.map(\.track.display.title)
                )
            }
        }
    }

    @Test("Dropping a queue row moves it to the shown gap with one reorder")
    func dragQueuedEntryMovesItToTheDropGap() async throws {
        let entry = Self.manual[0]
        let order = [Self.manual[1], Self.manual[0], Self.manual[2]]
        try await Fixture.open(upNext: Self.manual, pane: .queue) {
            playback,
            run in
            let table = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: QueueNSTableView.self)
            )
            let edge = table.convert(
                NSPoint(x: 100, y: table.rect(ofRow: 3).minY + 2),
                to: nil
            )
            let drag = QueueTableTests.FakeDrag(
                lane: "manual",
                entryId: entry.entryId,
                trackId: entry.track.trackId,
                from: 0,
                at: edge
            )
            let calls = try #require(run.fake?.line.calls)
            try await run.checkPlaybackInteraction(
                .reorderQueuedEntry,
                calls: [
                    RecordedCall("reorderEntry", "\(entry.entryId), manual, 1")
                ]
            ) {
                playback.upNext.owe(order)
            } perform: {
                #expect(table.draggingEntered(drag) == .move)
                #expect(table.draggingUpdated(drag) == .move)
                #expect(!calls.all.contains { $0.name == "reorderEntry" })
                #expect(table.performDragOperation(drag))
                let shown = try QueueTableTests.shownEntries(
                    of: table,
                    rows: 1...3
                )
                #expect(shown == order.map(\.entryId))
            } shows: { () async throws in
                #expect(
                    try titles(in: run, among: Self.manual)
                        == order.map(\.track.display.title)
                )
            }
        }
    }

    @Test("Clear up next leaves the playing track and Playing from")
    func clearUpNextLeavesPlayingFrom() async throws {
        try await clearLane(upNext: true)
    }

    @Test("Clear playing from leaves the playing track and Up next")
    func clearPlayingFromLeavesUpNext() async throws {
        try await clearLane(upNext: false)
    }

    private func clearLane(upNext: Bool) async throws {
        try await Fixture.open(
            upNext: Self.manual,
            upcoming: Self.upcoming,
            pane: .queue
        ) { playback, run in
            let button = try run.accessibleButton(
                upNext ? "Clear up next" : "Clear playing from"
            )
            let remaining = upNext ? Self.upcoming : Self.manual
            try await run.checkPlaybackInteraction(
                upNext ? .clearUpNext : .clearPlayingFrom,
                calls: [
                    RecordedCall(upNext ? "clearUpNext" : "clearPlayingFrom")
                ]
            ) {
                playback.queueStatus.owe(
                    Fixture.status(
                        upNext: upNext ? [] : Self.manual,
                        hasContext: upNext
                    )
                )
                if upNext { playback.upNext.owe([]) }
            } perform: {
                #expect(
                    AXUIElementPerformAction(button, kAXPressAction as CFString)
                        == .success
                )
            } shows: { () async throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(
                    try titles(in: run, among: Self.manual + Self.upcoming)
                        == remaining.map(\.track.display.title)
                )
            }
        }
    }

    @Test("Shuffle shows the upcoming tracks in shuffled order")
    func shuffleShowsShuffledUpcomingTracks() async throws {
        try await shuffle(from: false)
    }

    @Test("Turning off shuffle restores the upcoming order")
    func turnOffShuffleRestoresUpcomingOrder() async throws {
        try await shuffle(from: true)
    }

    private func shuffle(from shuffled: Bool) async throws {
        try await Fixture.open(
            shuffled: shuffled,
            upNext: Self.manual,
            upcoming: Self.upcoming,
            pane: .queue
        ) { playback, run in
            let name = shuffled ? "Turn off shuffle" : "Shuffle"
            let button = try #require(
                run.elements(of: .button).last { run.names($0).contains(name) },
                "the transport offers \(name)"
            )
            let point = run.frame(of: button).center
            let selected = !shuffled
            let order =
                selected ? Array(Self.upcoming.reversed()) : Self.upcoming
            try await run.checkPlaybackInteraction(
                shuffled ? .turnOffQueueShuffle : .turnOnQueueShuffle,
                calls: [RecordedCall("setShuffle", "\(selected)")]
            ) {
                playback.upcoming = order
                playback.queueStatus.owe(
                    Fixture.status(
                        shuffled: selected,
                        upNext: Self.manual,
                        hasContext: true
                    )
                )
            } perform: {
                try run.click(at: point)
            } shows: { () async throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(
                    try titles(in: run, among: Self.manual + Self.upcoming)
                        == (Self.manual + order).map(\.track.display.title)
                )
                #expect(
                    try run.element(
                        named: selected ? "Turn off shuffle" : "Shuffle",
                        as: .button
                    ) != nil
                )
            }
        }
    }

    private func queueRow(_ entry: BridgeQueueEntry, in run: GridWindow) throws
        -> CGRect
    {
        let title = entry.track.display.title
        return try #require(
            run.texts().first { $0.text == title }?.frame,
            "the queue lists no \(title)"
        )
    }

    private func titles(in run: GridWindow, among entries: [BridgeQueueEntry])
        throws -> [String]
    {
        let words = Set(entries.map(\.track.display.title))
        guard
            let table = run.window.contentView?
                .firstDescendant(ofType: QueueNSTableView.self)
        else {
            return []
        }
        let visible = table.convert(table.visibleRect, to: nil)
        return try run.texts()
            .filter {
                words.contains($0.text)
                    && visible.contains(run.windowPoint($0.frame.center))
            }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map(\.text)
    }
}
