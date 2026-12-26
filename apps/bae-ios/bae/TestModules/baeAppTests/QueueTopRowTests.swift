import BaeKit
import FakeCore
import XCTest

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

    func testTheRowsStayWhenTheTopOneLeavesWithThoseAboveIt() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        let playback = player.library.handle.fakePlayback
        // Track 020 is the first row under the pinned heading.
        let fewer = Array(Self.tracks.dropFirst(21))
        try await assertStays("Track 021", on: player.screen) {
            playback.oweUpcomingWindow(0..<60, of: fewer, topRowMovedBy: 0)
            playback.oweUpcomingCount(fewer.count)
        }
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

    func testCoreKeepsNoRowUntilItHasStoredADrop() async throws {
        let player = try await openQueue(scrolledBy: 1200)
        XCTAssertTrue(try rowsOnScreen(player).keepsTopRow)
        let lifted = try await player.screen.element(.any(containing: "Track 024"))
        let target = try await player.screen.element(.any(containing: "Track 021"))
        player.library.line.hold(call: "reorderEntry")

        try player.screen.moveRow(lifted, to: target)
        try await player.untilCalled("reorderEntry")
        try await player.screen.untilSettled("the queue to show the drop")
        XCTAssertFalse(try rowsOnScreen(player).keepsTopRow)

        var moved = Self.tracks
        moved.insert(moved.remove(at: 24), at: 21)
        try await assertStays("Track 024", on: player.screen) {
            player.library.handle.fakePlayback.oweUpcomingRows(moved)
            XCTAssertTrue(player.library.line.handOnHeld(call: "reorderEntry"))
        }
        XCTAssertTrue(try rowsOnScreen(player).keepsTopRow)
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
