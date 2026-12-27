import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §5.3 *Playlists*: an entry dragged within a playlist, and tracks
/// dragged from the window onto a playlist or its entries.
@MainActor
@Suite("Playlist drags", .serialized)
struct PlaylistDragTests {
    private typealias Fixture = PlaybackInteractionWindow

    private static let entries = ["Harbor Lights", "Second Floor", "Last Exit"]
    private static let id = FakePlaylistState.nightDriveId
    /// The track dragged in from elsewhere in the window.
    private static let dragged = FakePlaylistState.firstDiscTrack
    private static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "Test failure"
    )

    @Test("A move that core refuses puts the row back and says why")
    func aMoveThatFailsPutsTheRowBack() async throws {
        let playlists = FakePlaylistState.household()
        playlists.refuse(.moveEntry, with: Self.busy)
        try await Fixture.openPlaylistPage(of: playlists) { run, line in
            // The harness's window takes the app's alert as the main window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                line.hold(call: "movePlaylistEntry")
                try Self.dragFirstBelowLast(in: run)
                try await run.settled("core to receive the move") {
                    !run.calls("movePlaylistEntry").isEmpty
                }
                let moved = Array(Self.entries[1...]) + [Self.entries[0]]
                #expect(try Self.order(in: run) == moved)

                #expect(line.handOnHeld(call: "movePlaylistEntry"))
                try await run.settled("the alert to show") {
                    run.window.attachedSheet != nil
                }
                #expect(try Self.order(in: run) == Self.entries)
                try await run.closeAlert(
                    saying: try #require(DisplayError(Self.busy)).line
                )
            }
        }
    }

    @Test("A read that fails during a move takes the rows away")
    func aReadThatFailsDuringAMoveTakesTheRowsAway() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylistPage(of: playlists) { run, line in
            try await run.withKeyFocus {
                line.hold(call: "movePlaylistEntry")
                try Self.dragFirstBelowLast(in: run)
                try await run.settled("core to receive the move") {
                    !run.calls("movePlaylistEntry").isEmpty
                }
                playlists.fail(.entries, of: Self.id, with: Self.busy)
                try await run.settled("the failure to show") {
                    try run.lists("Could not read your library")
                }
                for entry in Self.entries {
                    #expect(try !run.lists(entry), "\(run.shownWords())")
                }
                #expect(line.handOnHeld(call: "movePlaylistEntry"))
                try await run.settled()
            }
        }
    }

    @Test("A header read that fails during a drag ends the drag")
    func aHeaderReadThatFailsDuringADragEndsTheDrag() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
            try await run.withKeyFocus {
                let first = try run.textFrame(Self.entries[0])
                let third = try run.textFrame(Self.entries[2])
                let listed = Self.linePlaces(from: first, to: third)
                let above = CGPoint(
                    x: third.midX,
                    y: first.midY - first.height / 4
                )
                try run.dragAndHold(from: third.center, to: above)
                try await run.settled()
                // The dragged copy shows the entry's title a second time.
                #expect(try Self.shows(Self.entries[2], in: run) == 2)
                playlists.fail(.head, of: Self.id, with: Self.busy)
                try await run.settled("the failure to show") {
                    try run.lists("Could not read your library")
                }
                // The rows and the dragged copy are gone.
                #expect(try Self.shows(Self.entries[2], in: run) == 0)
                try run.release(at: above)
                try await run.settled()
                #expect(run.calls("movePlaylistEntry") == [])
                // The page shows again with no copy and no line.
                try playlists.rename(Self.id, to: "Night Walk")
                try await run.settled("the page to show again") {
                    try run.lists(Self.entries[2])
                }
                #expect(try Self.shows(Self.entries[2], in: run) == 1)
                #expect(try Self.accentLines(downThe: listed, in: run) == [])
                #expect(try Self.order(in: run) == Self.entries)
            }
        }
    }

    @Test("A playlist that stops being yours during a drag takes no move")
    func aPlaylistThatStopsBeingYoursMidDragTakesNoDrop() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
            try await run.withKeyFocus {
                let first = try run.textFrame(Self.entries[0])
                let third = try run.textFrame(Self.entries[2])
                let listed = Self.linePlaces(from: first, to: third)
                let above = CGPoint(
                    x: third.midX,
                    y: first.midY - first.height / 4
                )
                try run.dragAndHold(from: third.center, to: above)
                try await run.settled()
                // The dragged copy shows the entry's title a second time.
                #expect(try Self.shows(Self.entries[2], in: run) == 2)
                try playlists.disown(Self.id)
                try await run.settled()
                // The drag is over: no copy and no line.
                #expect(try Self.shows(Self.entries[2], in: run) == 1)
                #expect(try Self.accentLines(downThe: listed, in: run) == [])
                try run.release(at: above)
                try await run.settled()
                #expect(run.calls("movePlaylistEntry") == [])
                #expect(try Self.order(in: run) == Self.entries)
            }
        }
    }

    @Test("A playlist that stops being yours during a drag takes no tracks")
    func aPlaylistThatStopsBeingYoursMidDragTakesNoTracks() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylistPage(
            of: playlists,
            albumTrackIds: [Self.dragged.trackId]
        ) { run, _ in
            let first = try run.textFrame(Self.entries[0])
            let second = try run.textFrame(Self.entries[1])
            let third = try run.textFrame(Self.entries[2])
            let listed = Self.linePlaces(from: first, to: third)
            let drag = Self.drag(at: first.union(second).center, in: run)
            try drag.hold(in: run.window)
            try await run.settled()
            #expect(try Self.accentLines(downThe: listed, in: run).count == 1)
            try playlists.disown(Self.id)
            try await run.settled()
            #expect(try Self.accentLines(downThe: listed, in: run) == [])
            #expect(try drag.update(in: run.window) == [])
            try await run.settled()
            #expect(try Self.accentLines(downThe: listed, in: run) == [])
            #expect(try !drag.letGo(in: run.window))
            try await run.settled()
            #expect(run.calls("insertTracksIntoPlaylist") == [])
            #expect(try Self.order(in: run) == Self.entries)
        }
    }

    @Test("An entry dropped off the list stays where it was")
    func anEntryDroppedOutsideThePageStays() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let first = try run.textFrame(Self.entries[0])
                let third = try run.textFrame(Self.entries[2])
                let listed = Self.linePlaces(from: first, to: third)
                // The top of the window, over its title bar.
                let outside = CGPoint(x: third.midX, y: 4)
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.movePlaylistEntry),
                    on: line,
                    perform: {
                        try run.dragAndHold(from: third.center, to: outside)
                        try await run.settled()
                        #expect(
                            try Self.accentLines(downThe: listed, in: run)
                                == []
                        )
                        try run.release(at: outside)
                    },
                    shows: { () throws in
                        #expect(run.calls("movePlaylistEntry") == [])
                        #expect(try Self.order(in: run) == Self.entries)
                    }
                )
            }
        }
    }

}

/// Tracks dragged from the window onto a playlist or its entries.
extension PlaylistDragTests {
    @Test("Tracks dragged over another person's playlist add nothing")
    func anotherPersonsPlaylistTakesNoTracks() async throws {
        try await Fixture.openPlaylistPage(
            "Shared Mix",
            albumTrackIds: [Self.dragged.trackId]
        ) { run, _ in
            let only = try run.textFrame(Self.entries[0])
            let drag = Self.drag(
                at: CGPoint(x: only.midX, y: only.midY + only.height / 4),
                in: run
            )
            #expect(try drag.hold(in: run.window) == [])
            try await run.settled()
            let around = only.insetBy(dx: 0, dy: -only.height)
            #expect(try Self.accentLines(downThe: around, in: run) == [])
            #expect(try !drag.letGo(in: run.window))
            try await run.settled()
            #expect(run.calls("insertTracksIntoPlaylist") == [])
        }
    }

    @Test("Tracks dropped between two entries go there")
    func tracksDroppedBetweenEntriesAreAddedThere() async throws {
        try await Fixture.openPlaylistPage(
            albumTrackIds: [Self.dragged.trackId]
        ) { run, line in
            let first = try run.textFrame(Self.entries[0])
            let second = try run.textFrame(Self.entries[1])
            let between = first.union(second)
            let drag = Self.drag(
                // Below the middle of the first entry's row, whose title
                // is above that middle.
                at: CGPoint(
                    x: first.midX,
                    y: first.midY + (second.midY - first.midY) * 0.4
                ),
                in: run
            )
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.dropTracksIntoPlaylist),
                on: line,
                perform: {
                    line.hold(call: "insertTracksIntoPlaylist")
                    try drag.hold(in: run.window)
                    try await run.settled()
                    let marked = try Self.accentLines(
                        downThe: between,
                        in: run
                    )
                    // One line, between the two entries.
                    #expect(
                        marked.count == 1
                            && marked.allSatisfy {
                                $0 > first.maxY && $0 < second.minY
                            },
                        "\(marked)"
                    )
                    #expect(try drag.letGo(in: run.window))
                    try await run.settled("core to receive the tracks") {
                        !run.calls("insertTracksIntoPlaylist").isEmpty
                    }
                    // The line stays where the tracks go until the write
                    // returns.
                    #expect(
                        try Self.accentLines(downThe: between, in: run)
                            == marked
                    )
                    #expect(line.handOnHeld(call: "insertTracksIntoPlaylist"))
                },
                shows: { () throws in
                    try Self.expectAddedAfterTheFirst(in: run)
                }
            )
        }
    }

    @Test("Tracks dropped on an empty playlist go in as its first")
    func tracksDroppedOnAnEmptyPlaylistStartIt() async throws {
        try await Fixture.openPlaylistPage(
            "Playlist To Edit",
            albumTrackIds: [Self.dragged.trackId]
        ) { run, line in
            let play = try run.control("Play", as: .button)
            let head = run.frame(of: play)
            // The place the empty list keeps, under the playlist's head.
            let empty = CGRect(
                x: head.minX,
                y: head.maxY + 2,
                width: head.width,
                height: ThemeSpace.section + ThemeSpace.page
            )
            // The list starts a section's space under the head.
            let top = head.maxY + ThemeSpace.section
            let drag = Self.drag(
                at: CGPoint(x: empty.midX, y: top + ThemeSpace.page / 2),
                in: run
            )
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.dropTracksIntoPlaylist),
                on: line,
                perform: {
                    try drag.hold(in: run.window)
                    try await run.settled()
                    let marked = try Self.accentLines(downThe: empty, in: run)
                    // One line, at the top of the empty list.
                    #expect(
                        marked.count == 1
                            && marked.allSatisfy { abs($0 - top) < 4 },
                        "\(marked) with the list's top at \(top)"
                    )
                    #expect(try drag.letGo(in: run.window))
                    try await run.settled("core to receive the tracks") {
                        !run.calls("insertTracksIntoPlaylist").isEmpty
                    }
                },
                shows: { () throws in
                    #expect(
                        run.calls("insertTracksIntoPlaylist") == [
                            "playlist-to-edit, \([Self.dragged.trackId]), \(BridgeInsertPlace.start)"
                        ]
                    )
                    #expect(try run.lists(Self.dragged.display.title))
                }
            )
        }
    }

    @Test("Tracks dropped on a playlist in the list go to its end")
    func tracksDroppedOnAPlaylistsRowGoToItsEnd() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylists(
            playlists,
            albumTrackIds: [Self.dragged.trackId]
        ) { run, line in
            let own = run.frame(of: try run.playlistRow("Night Drive"))
            let theirs = run.frame(of: try run.playlistRow("Shared Mix"))
            let drag = Self.drag(at: own.center, in: run)
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.dropTracksOnPlaylist),
                on: line,
                perform: {
                    try drag.hold(in: run.window)
                    try await run.settled()
                    // The row is marked, at its top and bottom, until the
                    // drop.
                    let marked = try Self.accentLines(downThe: own, in: run)
                    #expect(marked.count == 2, "\(marked)")
                    #expect(
                        try Self.accentLines(downThe: theirs, in: run) == []
                    )
                    #expect(try drag.letGo(in: run.window))
                    try await run.settled("core to receive the tracks") {
                        !run.calls("appendTracksToPlaylist").isEmpty
                    }
                },
                shows: { () throws in
                    #expect(try Self.accentLines(downThe: own, in: run) == [])
                    #expect(
                        run.calls("appendTracksToPlaylist") == [
                            "\(Self.id), \([Self.dragged.trackId])"
                        ]
                    )
                }
            )

            let refused = Self.drag(at: theirs.center, in: run)
            try refused.hold(in: run.window)
            try await run.settled()
            #expect(try Self.accentLines(downThe: theirs, in: run) == [])
            _ = try refused.letGo(in: run.window)
            try await run.settled()
            #expect(run.calls("appendTracksToPlaylist").count == 1)
        }
    }

}

/// What the drags' tests read in the window and send to it.
extension PlaylistDragTests {
    /// Expects the dragged track to have gone in after Night Drive's first
    /// entry, with no line left.
    private static func expectAddedAfterTheFirst(in run: GridWindow) throws {
        let place = BridgeInsertPlace.beside(
            place: .after(positionId: "\(id)-harbor-lights")
        )
        #expect(
            run.calls("insertTracksIntoPlaylist") == [
                "\(id), \([dragged.trackId]), \(place)"
            ]
        )
        let added = dragged.display.title
        let titles = [entries[0], added] + entries[1...]
        #expect(try order(of: titles, in: run) == titles)
        let now = try run.textFrame(entries[0]).union(run.textFrame(added))
        #expect(try accentLines(downThe: now, in: run) == [])
    }

    /// How many times the window shows the text `words`.
    private static func shows(_ words: String, in run: GridWindow) throws
        -> Int
    {
        try run.texts().filter { $0.text == words }.count
    }

    /// From above the row of the entry titled at `first` to below the row of
    /// the one titled at `last`, which is where a line between or beside
    /// those rows shows.
    private static func linePlaces(from first: CGRect, to last: CGRect)
        -> CGRect
    {
        first.union(last).insetBy(dx: 0, dy: -first.height)
    }

    /// Drags the first entry of Night Drive below the last and lets go.
    private static func dragFirstBelowLast(in run: GridWindow) throws {
        let first = try run.textFrame(entries[0])
        let last = try run.textFrame(entries[2])
        try run.drag(
            from: first.center,
            to: CGPoint(x: first.center.x, y: last.maxY)
        )
    }

    /// A drag of the track dragged from elsewhere in the window, over
    /// `point`.
    private static func drag(at point: CGPoint, in run: GridWindow)
        -> FakeDrag
    {
        FakeDrag(
            payload: dragged.trackId,
            type: .string,
            operations: [.copy],
            at: run.inWindow(point)
        )
    }

    /// `titles` in the order the window draws them, top to bottom.
    private static func order(
        of titles: [String] = entries,
        in run: GridWindow
    ) throws -> [String] {
        try titles.sorted {
            try run.textFrame($0).minY < run.textFrame($1).minY
        }
    }

    /// The tops of the lines in the accent that the window draws down the
    /// middle of `rect`, in points from the window's top left: an insert
    /// line, or the top and bottom of a marked row's border.
    private static func accentLines(
        downThe rect: CGRect,
        in run: GridWindow
    ) throws -> [CGFloat] {
        let accent = try CapturedColour(NSColor(Theme.accent), in: run.window)
        let content = try #require(run.window.contentView)
        let strip = content.convert(
            NSRect(
                origin: run.inWindow(CGPoint(x: rect.midX, y: rect.maxY)),
                size: NSSize(width: 1, height: rect.height)
            ),
            from: nil
        )
        let bitmap = try SnapshotTestSupport.bitmap(of: content, in: strip)
        let scale = CGFloat(bitmap.pixelsHigh) / strip.height
        var lines: [CGFloat] = []
        var inLine = false
        for row in 0..<bitmap.pixelsHigh {
            // The soft accent fill under a marked row and the pane's
            // background are further from the accent than a capture moves it.
            let isAccent = try accent.isAt(x: 0, y: row, of: bitmap)
            if isAccent && !inLine {
                lines.append(rect.minY + CGFloat(row) / scale)
            }
            inLine = isAccent
        }
        return lines
    }
}
