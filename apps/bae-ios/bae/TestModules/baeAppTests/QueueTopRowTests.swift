import BaeKit
import FakeCore
import XCTest

@testable import ShotsHarness
@testable import baeAppTestSupport

/// The iPhone's queue keeps the row at its top on screen where it was as
/// tracks come or go above the rows on screen, and tells core whether that row
/// is one of the upcoming tracks, whose window core moves with it.
///
/// Spec, §9.2, *Long lists*.
@MainActor
final class QueueTopRowTests: HostedTestCase {
    private static let tracks = entries("Track", 200)

    func testTracksThatArriveAboveLeaveTheTopRowInPlace() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        let before = try rowsOnScreen(player)
        XCTAssertTrue(before.keepsTopRow)

        let one = Self.entries("Added", 1) + Self.tracks
        try await assertStays("Track 020", on: player.screen) {
            playback.oweUpcomingWindow(0..<60, of: one, topRowMovedBy: 1)
            playback.oweUpcomingCount(one.count)
        }
        // More than a window of tracks, so the list builds the kept row anew.
        let many = Self.entries("More", 100) + one
        try await assertStays("Track 020", on: player.screen) {
            playback.oweUpcomingWindow(100..<160, of: many, topRowMovedBy: 100)
            playback.oweUpcomingCount(many.count)
        }

        XCTAssertEqual(
            try rowsOnScreen(player),
            BridgeRowsOnScreen(
                first: before.first + 101,
                last: before.last + 101,
                keepsTopRow: true
            )
        )
    }

    /// The scroll reaches its end before the queue has built the rows there.
    func testAScrollPastTheBuiltRowsKeepsTheTopRow() async throws {
        let player = try await openQueue()
        XCTAssertFalse(try rowsOnScreen(player).keepsTopRow)

        try await player.screen.scroll(1200, step: 1200)
        try await player.screen.untilSettled("the queue to scroll")

        XCTAssertTrue(try rowsOnScreen(player).keepsTopRow)
    }

    /// Many steps of the scroll fall in one frame, and the last one alone
    /// reaches the top.
    func testAFastScrollBackToTheTopKeepsNoRow() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        XCTAssertTrue(try rowsOnScreen(player).keepsTopRow)

        try await player.screen.scroll(-1200, step: -8)
        try await player.screen.untilSettled("the queue to scroll to its top")

        XCTAssertFalse(try rowsOnScreen(player).keepsTopRow)
    }

    func testTheCountOfTracksThatArriveAboveMayComeFirst() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        let many = Self.entries("More", 100) + Self.tracks
        try await assertStays("Track 020", on: player.screen) {
            playback.oweUpcomingCount(many.count)
        }
        try await assertStays("Track 020", on: player.screen) {
            playback.oweUpcomingWindow(100..<160, of: many, topRowMovedBy: 100)
        }
    }

    func testTracksThatLeaveAboveLeaveTheTopRowInPlace() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        let fewer = Array(Self.tracks.dropFirst(5))
        try await assertStays("Track 020", on: player.screen) {
            playback.oweUpcomingWindow(0..<60, of: fewer, topRowMovedBy: -5)
            playback.oweUpcomingCount(fewer.count)
        }
    }

    func testTheNextTrackTakesThePlaceOfATopTrackThatLeaves() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        // Track 020 is the first row under the pinned heading.
        let top = try await player.screen.element(.any(containing: "Track 020")).frame
        var fewer = Self.tracks
        fewer.remove(at: 20)

        playback.oweUpcomingWindow(0..<60, of: fewer, topRowMovedBy: 0)
        playback.oweUpcomingCount(fewer.count)
        try await player.screen.untilSettled("the queue to take the rows")

        let next = try await player.screen.element(.any(containing: "Track 021")).frame
        XCTAssertEqual(next.minY, top.minY, accuracy: 0.5)
    }

    func testAQueueAtItsTopShowsATrackThatArrivesFirst() async throws {
        let player = try await openQueue()
        let playback = player.library.handle.fakePlayback
        XCTAssertFalse(try rowsOnScreen(player).keepsTopRow)
        let first = try await player.screen.element(.any(containing: "Track 000")).frame

        playback.oweUpcoming(Self.entries("Added", 1) + Self.tracks)
        try await player.screen.untilSettled("the queue to take the track")

        let added = try await player.screen.element(.any(containing: "Added 000")).frame
        XCTAssertEqual(added.minY, first.minY, accuracy: 0.5)
    }

    func testAnUpNextRowOnTopStaysAndCoreKeepsNoRowOfTheUpcomingTracks() async throws {
        let upNext = Self.entries("Next", 20)
        let player = try await openQueue(upNext: upNext, scrolledBy: 800)
        XCTAssertFalse(try rowsOnScreen(player).keepsTopRow)

        try await assertStays("Next 017", on: player.screen) {
            player.library.handle.deliverUpNext(Array(upNext.dropFirst(3)))
            player.library.handle.deliverQueueStatus(
                .fake(upNextCount: 17, hasContext: true, sourceTitle: FakePlaybackState.album)
            )
        }
        XCTAssertFalse(try rowsOnScreen(player).keepsTopRow)

        try await player.screen.scroll(1200)
        try await player.screen.untilSettled("the queue to scroll")
        XCTAssertTrue(try rowsOnScreen(player).keepsTopRow)
    }

    func testCoreFollowsTheFirstTrackThatADropDidNotMove() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let before = try rowsOnScreen(player)
        XCTAssertTrue(before.keepsTopRow)

        // The lifted track is on top now, above Track 020.
        try await moveHeld("Track 024", to: "Track 020", of: player)

        let during = try rowsOnScreen(player)
        XCTAssertTrue(during.keepsTopRow)
        XCTAssertEqual(during.first, before.first)
        XCTAssertTrue(player.library.line.handOnHeld(call: "reorderEntry"))
    }

    func testARefusedDropAtTheTopLeavesTheOtherRowsInPlace() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        player.library.handle.fakePlayback.reorderRefusal = BridgeError.Diagnostic(
            category: .database,
            detail: "Test move refusal"
        )
        try await moveHeld("Track 024", to: "Track 020", of: player)

        try await assertStays("Track 020", on: player.screen) {
            XCTAssertTrue(player.library.line.handOnHeld(call: "reorderEntry"))
        }
    }

    func testTracksAddedAboveDuringAMoveLeaveTheRowsInPlace() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        try await moveHeld("Track 024", to: "Track 021", of: player)
        let lifted = try await player.screen.element(.any(containing: "Track 024")).frame

        let many = Self.entries("More", 100) + Self.tracks
        try await assertStays("Track 020", on: player.screen) {
            playback.oweUpcomingWindow(100..<160, of: many, topRowMovedBy: 100)
            playback.oweUpcomingCount(many.count)
        }

        let after = try await player.screen.element(.any(containing: "Track 024")).frame
        XCTAssertEqual(after.minY, lifted.minY, accuracy: 0.5)
        XCTAssertTrue(player.library.line.handOnHeld(call: "reorderEntry"))
    }

    func testATrackThatArrivesDuringADragLeavesTheRowsUnderTheFinger() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let finger = try fingerDown(on: player.screen)
        // The first steps go to the drag's start, before the rows follow.
        for _ in 0..<4 { try await finger.moveUp(Self.step) }
        XCTAssertTrue(try player.screen.scrollViewUnderMiddle().isDragging)

        var rows = trackTops(player.screen)
        try await whileATrackArrivesAbove(player) {
            try await finger.moveUp(Self.step)
            rows = try assertMoved(player.screen, from: rows, Self.isOneStep)
        }
        for _ in 0..<4 {
            try await finger.moveUp(Self.step)
            rows = try assertMoved(player.screen, from: rows, Self.isOneStep)
        }
        try finger.lift()
    }

    func testATrackThatArrivesDuringACoastEndsItWithTheRowsInPlace() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let scroll = try player.screen.scrollViewUnderMiddle()
        let finger = try fingerDown(on: player.screen)
        for _ in 0..<12 { try await finger.moveUp(3 * Self.step) }
        try finger.lift()
        XCTAssertTrue(scroll.isDecelerating)

        // The coast moves the rows up. Rows that lost their place would go down
        // by the added row's height.
        var rows = trackTops(player.screen)
        try await whileATrackArrivesAbove(player) {
            await DisplayFrames.wait()
            rows = try assertMoved(player.screen, from: rows) { $0 <= 0 }
        }

        XCTAssertFalse(scroll.isDecelerating)
        for _ in 0..<4 {
            await DisplayFrames.wait()
            rows = try assertMoved(player.screen, from: rows) { $0 == 0 }
        }
    }

    /// How far a finger moves in one frame. As the rows change, UIKit shifts the
    /// offset by multiples of 4 points, and drops a step that ends at the offset
    /// from before the change, so a step is no such multiple.
    private static let step: CGFloat = 7

    /// Whether rows that `moved` followed one step of the finger. UIKit guesses
    /// that a row it has not laid out is 4 points shorter than it is, and a frame
    /// that corrects the guess for a row above moves the rows by as much.
    private static func isOneStep(_ moved: CGFloat) -> Bool {
        abs(moved + step) <= 4
    }

    /// Puts a finger down on a row below the middle of the queue.
    private func fingerDown(on screen: HostedScreen) throws -> HostedFinger {
        let window = screen.window
        return try HostedFinger(
            down: CGPoint(x: window.bounds.midX, y: window.bounds.midY + 150),
            in: window
        )
    }

    /// Adds a track above the rows on screen, and runs `frame` until the queue
    /// has taken it and drawn a frame with it.
    private func whileATrackArrivesAbove(
        _ player: PlayerFixture,
        _ frame: () async throws -> Void
    ) async throws {
        let line = player.library.line
        let playback = player.library.handle.fakePlayback
        let more = Self.entries("Added", 1) + Self.tracks
        playback.oweUpcomingWindow(0..<60, of: more, topRowMovedBy: 1)
        playback.oweUpcomingCount(more.count)
        while try FakeSettling.unsettled(line: line, windowWork: nil) != nil {
            try await frame()
        }
        try await frame()
    }

    /// Where the row of each upcoming track on screen starts.
    private func trackTops(_ screen: HostedScreen) -> [String: CGFloat] {
        Dictionary(
            screen.all(.any(containing: "Track ")).map { ($0.label, $0.frame.minY) },
            uniquingKeysWith: min
        )
    }

    /// Checks that each row still on screen moved from its place in `before` as
    /// `allowed` says, and gives the rows' places now.
    private func assertMoved(
        _ screen: HostedScreen,
        from before: [String: CGFloat],
        file: StaticString = #filePath,
        line: UInt = #line,
        _ allowed: (CGFloat) -> Bool
    ) throws -> [String: CGFloat] {
        let now = trackTops(screen)
        let moves = now.compactMap { name, top in
            before[name].map { (name, top - $0) }
        }
        XCTAssertFalse(moves.isEmpty, "no row stayed on screen", file: file, line: line)
        for (name, moved) in moves where !allowed(moved) {
            XCTFail("\(name) moved by \(moved)", file: file, line: line)
        }
        return now
    }

    /// Drops the row of the track `name` on the row of the track `target`,
    /// and holds the move on its way to core.
    private func moveHeld(
        _ name: String,
        to target: String,
        of player: PlayerFixture
    ) async throws {
        let lifted = try await player.screen.element(.any(containing: name))
        let destination = try await player.screen.element(.any(containing: target))
        player.library.line.hold(call: "reorderEntry")

        try player.screen.moveRow(lifted, to: destination)
        try await player.untilCalled("reorderEntry")
        try await player.screen.untilSettled("the queue to show the drop")
    }

    /// The queue of `upNext` and `tracks`, scrolled `points` down.
    private func openQueue(
        upNext: [BridgeQueueEntry] = [],
        scrolledBy points: CGFloat = 0
    ) async throws -> PlayerFixture {
        let player = try await PlayerFixture.open(
            for: self,
            fullPlayer: true,
            upNext: upNext,
            playingFrom: Self.tracks
        )
        try await player.openQueue()
        try await player.screen.untilSettled("the queue to expand")
        try await player.screen.scroll(points)
        try await player.screen.untilSettled("the queue to scroll")
        return player
    }

    /// The rows on screen as the queue last told core.
    private func rowsOnScreen(_ player: PlayerFixture) throws -> BridgeRowsOnScreen {
        try player.library.lastRowsOnScreen("upcomingView.setVisible")
    }

    private static func entries(_ name: String, _ count: Int) -> [BridgeQueueEntry] {
        ListTopRowTests.numbered(name, count).map(FakePlaybackState.entry)
    }
}

// MARK: - A scroll or another list during a move

extension QueueTopRowTests {
    /// Shuffle while the move is out opens another list, whose sum starts at
    /// 0, so the gap keeps the place it has.
    func testAListReplacedDuringAMoveLeavesTheLiftedTrackInPlace() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        let more = Self.entries("Added", 5) + Self.tracks
        playback.oweUpcomingWindow(0..<60, of: more, topRowMovedBy: 5)
        playback.oweUpcomingCount(more.count)
        try await player.screen.untilSettled("the queue to take the tracks")
        try await moveHeld("Track 024", to: "Track 021", of: player)

        try await assertStays("Track 024", on: player.screen) {
            player.library.handle.deliverQueueStatus(
                .fake(hasContext: true, shuffled: true, sourceTitle: FakePlaybackState.album)
            )
        }
        XCTAssertTrue(player.calls.contains { $0.hasPrefix("subscribeUpcomingView(true") })
        XCTAssertTrue(player.library.line.handOnHeld(call: "reorderEntry"))
    }

    /// The drop moves Track 020, the one core follows, a place down. A scroll
    /// up then brings a row on top that the move does not move.
    func testAScrollUpDuringAMoveKeepsTheRowsInPlaceAtItsReturn() async throws {
        try await assertAScrollDuringAMoveLeavesTheRows(by: -0.5, onTop: 19)
    }

    /// The same, with a scroll down past the place the dragged row was at.
    func testAScrollDownDuringAMoveKeepsTheRowsInPlaceAtItsReturn() async throws {
        try await assertAScrollDuringAMoveLeavesTheRows(by: 5.5, onTop: 25)
    }

    /// More than a screen up, the row on top is one that core has not read.
    func testAScrollPastAScreenDuringAMoveKeepsTheRowsInPlace() async throws {
        try await assertAScrollDuringAMoveLeavesTheRows(
            by: -14.5,
            onTop: 4,
            reading: 12..<72,
            watching: 12
        )
    }

    /// Drops Track 024 on Track 020, has core store the move while its write is
    /// out and read the places of `window`, scrolls `rows` rows, checks that
    /// the queue then names the row that starts on top, at place `top`, and
    /// that the write's return leaves the track at place `watched` where it is.
    private func assertAScrollDuringAMoveLeavesTheRows(
        by rows: CGFloat,
        onTop top: Int,
        reading window: Range<Int> = 0..<60,
        watching watched: Int? = nil
    ) async throws {
        let player = try await openQueue(scrolledBy: 1200)
        try await moveHeld("Track 024", to: "Track 020", of: player)
        var moved = Self.tracks
        moved.insert(moved.remove(at: 24), at: 20)
        player.library.handle.fakePlayback.oweUpcomingWindow(
            window,
            of: moved,
            topRowMovedBy: 1
        )
        try await player.screen.untilSettled("the queue to take the move")
        let row = try await player.screen.element(.any(containing: "Track 022")).frame
        let next = try await player.screen.element(.any(containing: "Track 023")).frame

        // One step, which scrolls up as well as down.
        let distance = rows * (next.minY - row.minY)
        try await player.screen.scroll(distance, step: distance)
        try await player.screen.untilSettled("the queue to scroll")

        XCTAssertEqual(try rowsOnScreen(player).first, UInt64(top))
        let name = String(format: "Track %03d", watched ?? top)
        try await assertStays(name, on: player.screen) {
            XCTAssertTrue(player.library.line.handOnHeld(call: "reorderEntry"))
        }
    }
}
