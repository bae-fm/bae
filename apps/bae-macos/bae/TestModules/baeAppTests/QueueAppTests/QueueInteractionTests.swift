import AppKit
import BaeKit
import FakeCore
import Testing

@testable import PlaybackPanes
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Queue interactions", .serialized)
struct QueueInteractionTests {
    private typealias Fixture = PlaybackInteractionWindow
    private static let manual = (0..<3)
        .map { index in
            BridgeQueueEntry(
                entryId: "m\(index + 1)",
                track: Fixture.queueTrack(index)
            )
        }
    private static let upcoming = (0..<2)
        .map { index in
            BridgeQueueEntry(
                entryId: "c\(index + 3)",
                track: Fixture.queueTrack(index + 3)
            )
        }

    @Test("Play in a queue row's menu shows that entry as now playing")
    func playQueuedEntryShowsItNowPlaying() async throws {
        try await playQueuedEntry(.queueAndPlaylists(.playQueuedEntry)) {
            run,
            point in
            try run.rightClick(at: point)
            try await run.chooseInMenu("Play")
        }
    }

    @Test("Double-clicking a queue row shows that entry as now playing")
    func doubleClickQueuedEntryShowsItNowPlaying() async throws {
        try await playQueuedEntry(
            .queueAndPlaylists(.playQueuedEntryByDoubleClick)
        ) { run, point in
            try run.doubleClick(at: point)
        }
    }

    private func playQueuedEntry(
        _ interaction: Interaction,
        perform: (HarnessWindow, CGPoint) async throws -> Void
    ) async throws {
        let entry = Self.manual[0]
        try await Fixture.open(upNext: [entry], pane: .queue) {
            playback,
            run,
            line in
            try await run.withKeyFocus {
                let row = try queueRow(entry, in: run)
                try await run.checkPlaybackInteraction(
                    interaction,
                    on: line,
                    call: RecordedCall("skipToEntry", entry.entryId)
                ) {
                    playback.oweNowPlaying(
                        entry.track,
                        playing: true,
                        volume: 0.25,
                        muted: false
                    )
                    playback.timeline.owe(Fixture.line(for: entry.track, at: 0))
                    playback.upNext.owe([])
                    try await run.settled()
                    playback.queueStatus.owe(Fixture.status())
                } perform: {
                    try await perform(run, row.center)
                } shows: { () throws in
                    #expect(try run.isPlaying(entry.track.display.title))
                    #expect(try run.lists("Queue is empty"))
                }
            }
        }
    }

    @Test("Remove from queue leaves the other entries in order")
    func removeQueuedEntryLeavesTheOtherEntries() async throws {
        try await removeQueuedEntry(.queueAndPlaylists(.removeQueuedEntry)) {
            run,
            point in
            try run.rightClick(at: point)
            try await run.chooseInMenu("Remove from queue")
        }
    }

    @Test(
        "Hovering reveals Remove and clicking it leaves the other entries in order"
    )
    func removeHoveredEntryLeavesTheOtherEntries() async throws {
        try await removeQueuedEntry(
            .queueAndPlaylists(.removeHoveredQueueEntry)
        ) { run, point in
            #expect(
                try run.element(named: "Remove from queue", as: .button) == nil
            )
            let location = run.inWindow(point)
            let row = try #require(
                run.view(under: location, as: QueueRowHostingView.self)
            )
            try HostedInput.hover(at: location, in: row, of: run.window)
            try await run.settled()
            let remove = try run.middle(of: "Remove from queue")
            try await run.pressAndRelease(at: remove)
        }
    }

    private func removeQueuedEntry(
        _ interaction: Interaction,
        perform: (HarnessWindow, CGPoint) async throws -> Void
    ) async throws {
        let entry = Self.manual[1]
        let remaining = [Self.manual[0], Self.manual[2]]
        try await Fixture.open(upNext: Self.manual, pane: .queue) {
            playback,
            run,
            line in
            try await run.withKeyFocus {
                let row = try queueRow(entry, in: run)
                line.hold(call: "removeEntry")
                try await run.checkPlaybackInteraction(
                    interaction,
                    on: line,
                    call: RecordedCall("removeEntry", entry.entryId)
                ) {
                    playback.upNext.owe(remaining)
                    try await run.settled()
                    try #require(line.handOnHeld(call: "removeEntry"))
                } perform: {
                    try await perform(run, row.center)
                } shows: { () throws in
                    #expect(
                        try titles(in: run, among: Self.manual)
                            == remaining.map(\.track.display.title)
                    )
                }
            }
        }
    }
}

extension QueueInteractionTests {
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
        ) { playback, run, line in
            let point = try run.middle(
                of:
                    upNext ? "Clear up next" : "Clear playing from"
            )
            let remaining = upNext ? Self.upcoming : Self.manual
            try await run.checkPlaybackInteraction(
                upNext
                    ? .queueAndPlaylists(.clearUpNext)
                    : .queueAndPlaylists(.clearPlayingFrom),
                on: line,
                call: RecordedCall(upNext ? "clearUpNext" : "clearPlayingFrom")
            ) {
                if upNext {
                    playback.upNext.owe([])
                }
                else {
                    playback.queueStatus.owe(
                        Fixture.status(upNext: Self.manual)
                    )
                }
            } perform: {
                try await run.pressAndRelease(at: point)
            } shows: { () throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(
                    try titles(in: run, among: Self.manual + Self.upcoming)
                        == remaining.map(\.track.display.title)
                )
            }
        }
    }

    @Test("Up next's heading offers Clear, Playing from's Clear and Shuffle")
    func laneHeadingsOfferClearAndShuffle() async throws {
        try await Fixture.open(
            upNext: Self.manual,
            upcoming: Self.upcoming,
            pane: .queue
        ) { _, run, _ in
            let table = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: QueueNSTableView.self),
                "The queue shows no table"
            )
            let shown = table.convert(table.visibleRect, to: nil)
            let buttons = try run.elements(of: .button)
                .filter {
                    shown.contains(run.inWindow(run.frame(of: $0).center))
                }
                .flatMap(run.names)
            #expect(
                buttons == ["Clear up next", "Clear playing from", "Shuffle"]
            )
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
        ) { playback, run, line in
            let name = shuffled ? "Turn off shuffle" : "Shuffle"
            let point = try transportShuffle(name, in: run)
            let selected = !shuffled
            let order =
                selected ? Array(Self.upcoming.reversed()) : Self.upcoming
            try await run.checkPlaybackInteraction(
                shuffled
                    ? .queueAndPlaylists(.turnOffQueueShuffle)
                    : .queueAndPlaylists(.turnOnQueueShuffle),
                on: line,
                call: RecordedCall("setShuffle", "\(selected)")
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
                try await run.pressAndRelease(at: point)
            } shows: { () throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(
                    try titles(in: run, among: Self.manual + Self.upcoming)
                        == (Self.manual + order).map(\.track.display.title)
                )
                _ = try transportShuffle(
                    selected ? "Turn off shuffle" : "Shuffle",
                    in: run
                )
            }
        }
    }

    private func transportShuffle(_ name: String, in run: HarnessWindow) throws
        -> CGPoint
    {
        let repeatPoint = try run.middle(of: "Repeat")
        let node = try #require(
            run.elements(of: .button)
                .first {
                    let point = run.frame(of: $0).center
                    return run.names($0).contains(name)
                        && abs(point.y - repeatPoint.y) < 1
                        && point.x < repeatPoint.x
                },
            "The transport offers \(name)"
        )
        return run.frame(of: node).center
    }

    private func queueRow(_ entry: BridgeQueueEntry, in run: HarnessWindow)
        throws
        -> CGRect
    {
        let title = entry.track.display.title
        return try #require(
            run.texts().first { $0.text == title }?.frame,
            "the queue lists no \(title)"
        )
    }

    private func titles(
        in run: HarnessWindow,
        among entries: [BridgeQueueEntry]
    )
        throws -> [String]
    {
        let words = Set(entries.map(\.track.display.title))
        let table = try #require(
            run.window.contentView?
                .firstDescendant(ofType: QueueNSTableView.self),
            "The queue shows no table"
        )
        let visible = table.convert(table.visibleRect, to: nil)
        return try run.texts()
            .filter {
                words.contains($0.text)
                    && visible.contains(run.inWindow($0.frame.center))
            }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map(\.text)
    }
}

extension QueueInteractionTests {
    @Test("Dropping a queue row moves it to the shown gap with one reorder")
    func dragQueuedEntryMovesItToTheDropGap() async throws {
        let entry = Self.manual[0]
        let order = [Self.manual[1], Self.manual[0], Self.manual[2]]
        let gap = BridgeQueueGap.between(
            above: Self.manual[1].entryId,
            below: Self.manual[2].entryId
        )
        try await Fixture.open(upNext: Self.manual, pane: .queue) {
            playback,
            run,
            line in
            try await run.withKeyFocus {
                let table = try #require(
                    run.window.contentView?
                        .firstDescendant(ofType: QueueNSTableView.self)
                )
                let edge = table.convert(
                    NSPoint(x: 100, y: table.rect(ofRow: 3).minY + 2),
                    to: nil
                )
                let start = run.inWindow(try queueRow(entry, in: run).center)
                line.hold(call: "reorderEntry")
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.reorderQueuedEntry),
                    on: line,
                    call: RecordedCall(
                        "reorderEntry",
                        "\(entry.entryId), \(gap)"
                    )
                ) {
                    let shown = try QueueTableTests.shownEntries(
                        of: table,
                        rows: 1...3
                    )
                    #expect(shown == order.map(\.entryId))
                    playback.upNext.owe(order)
                    try await run.settled()
                    try #require(line.handOnHeld(call: "reorderEntry"))
                } perform: {
                    try dragRow(from: start, to: edge, in: table, on: line)
                } shows: { () throws in
                    #expect(
                        try titles(in: run, among: Self.manual)
                            == order.map(\.track.display.title)
                    )
                }
            }
        }
    }

    private func dragRow(
        from start: CGPoint,
        to edge: CGPoint,
        in table: QueueNSTableView,
        on line: OwedAnswers
    ) throws {
        let window = try #require(table.window)
        let mark = line.calls.all.count
        let capture = CallLog<String>()
        table.startRowDrag = { item, _, _ in
            guard let board = item.item as? NSPasteboardItem,
                let payload = board.string(forType: .queueEntry)
            else {
                Issue.record("The row started a drag without a queue entry")
                return
            }
            capture.record(payload)
        }
        try HostedInput.sendPointer(
            .leftMouseDown,
            at: start,
            in: window
        )
        try HostedInput.sendPointer(
            .leftMouseDragged,
            at: edge,
            in: window
        )
        try HostedInput.sendPointer(
            .leftMouseUp,
            at: edge,
            in: window
        )
        #expect(capture.all.count == 1)
        let payload = try #require(
            capture.all.first,
            "The row started no drag"
        )
        let drag = QueueTableTests.queueDrag(payload: payload, at: edge)
        #expect(table.draggingEntered(drag) == .move)
        #expect(table.draggingUpdated(drag) == .move)
        // The insertion line shows at the gap the pointer is over.
        let insertionLine = try #require(
            QueueTableTests.insertionLine(of: table)
        )
        #expect(insertionLine.frame.midY == table.rect(ofRow: 3).minY)
        #expect(
            !line.calls.all.dropFirst(mark)
                .contains { $0.name == "reorderEntry" }
        )
        try #require(table.performDragOperation(drag))
    }
}
