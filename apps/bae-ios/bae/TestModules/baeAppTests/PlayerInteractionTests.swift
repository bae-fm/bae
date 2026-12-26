import BaeKit
import FakeCore
import ShownClock
import XCTest

@testable import baeAppTestSupport

/// The mini player and the full player, over a fake core whose playback is
/// paused or playing on a track of the library. Each test performs one
/// interaction as the person does, waits until the app has settled, reads the
/// budget check before it reads the window's accessibility tree, then checks
/// what the screen shows and which call the screen made.
///
/// Spec, §7.2: the mini player's track opens the full player; the full
/// player's controls play, pause, move between tracks, seek, set the volume
/// and the repeat mode, open the queue and the Play on sheet, and a pull down
/// closes it; §11.6: each view's work in an interaction stays within its
/// budget.
@MainActor
final class PlayerInteractionTests: HostedTestCase {
    func testTappingTheMiniPlayersTrackOpensTheFullPlayer() async throws {
        let player = try await PlayerFixture.open(for: self)
        let track = try await player.screen.element(HostedScreen.miniPlayer)
        let over = try await player.screen.performing(
            .openFullPlayer,
            settling: "the full player to show",
            until: { player.screen.find(HostedScreen.fullPlayerQueue) != nil }
        ) {
            try await player.screen.activate(track)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await player.screen.element(.any(starting: PlayerFixture.title))
        _ = try await player.screen.element(.button("Play"))
        _ = try await player.screen.element(.button("Previous"))
        _ = try await player.screen.element(.button("Next"))
        XCTAssertNil(player.screen.find(.button("Play on…")))
    }

    func testTappingTheMiniPlayersPlayResumesPlaybackAndItShowsPause() async throws {
        let player = try await PlayerFixture.open(for: self)
        let play = try await player.screen.element(.button("Play"))
        let over = try await player.screen.performing(
            .resumeFromMiniPlayer,
            settling: "the bar to show Pause",
            until: { player.screen.find(.button("Pause")) != nil }
        ) {
            try await player.screen.activate(play)
            try await player.untilCalled("resume")
            player.library.handle.deliverPlayback(.fakePlaying(PlayerFixture.track))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(player.screen.find(.button("Play")))
    }

    func testTappingTheMiniPlayersNextShowsTheNextTrack() async throws {
        let player = try await PlayerFixture.open(for: self)
        let next = try await player.screen.element(.button("Next"))
        let title = "Second Song"
        let following = FakePlaybackState.track(title)
        let over = try await player.screen.performing(
            .nextFromMiniPlayer,
            settling: "the bar to show \(title)",
            until: {
                player.screen.find(.button(starting: "Now playing, \(title)")) != nil
            }
        ) {
            try await player.screen.activate(next)
            try await player.untilCalled("nextTrack")
            player.library.handle.deliverPlayback(.fakePaused(following))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(player.screen.find(.button(starting: "Now playing, \(PlayerFixture.title)")))
    }

    func testTappingPauseInTheFullPlayerPausesPlaybackAndItShowsPlay() async throws {
        let player = try await PlayerFixture.open(for: self, playing: true, fullPlayer: true)
        let pause = try await player.screen.element(.button("Pause"))
        let over = try await player.screen.performing(
            .pauseInFullPlayer,
            settling: "the player to show Play",
            until: { player.screen.find(.button("Play")) != nil }
        ) {
            try await player.screen.activate(pause)
            try await player.untilCalled("pause")
            player.library.handle.deliverPlayback(.fakePaused(PlayerFixture.track))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingNextInTheFullPlayerShowsTheNextTrack() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let next = try await player.screen.element(.button("Next"))
        let title = "Second Song"
        let following = FakePlaybackState.track(title)
        let over = try await player.screen.performing(
            .nextInFullPlayer,
            settling: "the full player to show \(title)",
            until: { player.screen.find(.any(starting: title)) != nil }
        ) {
            try await player.screen.activate(next)
            try await player.untilCalled("nextTrack")
            player.library.handle.deliverPlayback(.fakePaused(following))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(player.screen.find(.any(starting: PlayerFixture.title)))
    }

    func testTappingPreviousInTheFullPlayerShowsThePreviousTrack() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let previous = try await player.screen.element(.button("Previous"))
        let title = "Zeroth Song"
        let earlier = FakePlaybackState.track(title)
        let over = try await player.screen.performing(
            .previousInFullPlayer,
            settling: "the full player to show \(title)",
            until: { player.screen.find(.any(starting: title)) != nil }
        ) {
            try await player.screen.activate(previous)
            try await player.untilCalled("previousTrack")
            player.library.handle.deliverPlayback(.fakePaused(earlier))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(player.screen.find(.any(starting: PlayerFixture.title)))
    }

    func testAdjustingThePositionLineSeeksAndTheLineShowsTheNewPosition() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let before = try await player.screen.element(.any(starting: "Position")).value
        let over = try await player.screen.performing(
            .seekInFullPlayer,
            settling: "the position line to show the new position",
            until: { player.screen.find(.any(starting: "Position"))?.value == "0:40" }
        ) {
            try await player.screen.adjust("Position", up: true)
            try await player.untilCalled("seekByRatio")
            player.library.handle.deliverTimeline(
                FakePlaybackState.timeline(of: PlayerFixture.track, positionMs: 40_000)
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotEqual(before, "0:40")
    }

    func testEachVolumeDecrementLowersTheShownLevel() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let over = try await player.screen.performing(
            .setVolume,
            settling: "the volume to reach the core",
            until: { player.calls.contains { $0.hasPrefix("setVolume(") } }
        ) {
            try await player.screen.adjust("Volume", up: false)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        // The write has returned and the level read still says full volume.
        try await player.screen.untilSettled("the slider to show the read") {
            player.screen.find(.any(starting: "Volume"))?.value == "100%"
        }
        for (volume, shown) in [(Float(0.9), "90%"), (0.8, "80%")] {
            if volume == 0.8 {
                try await player.screen.adjust("Volume", up: false)
            }
            player.library.handle.fakePlayback.owePlaybackValues(
                .fakePaused(PlayerFixture.track, volume: volume)
            )
            try await player.screen.untilSettled("the slider to show \(shown)") {
                player.screen.find(.any(starting: "Volume"))?.value == shown
            }
        }
        try await player.screen.untilSettled("both adjustments to reach playback") {
            player.library.calls(startingWith: "setVolume").count == 2
        }
        XCTAssertEqual(
            player.library.calls(startingWith: "setVolume"),
            [RecordedCall("setVolume", "0.9"), RecordedCall("setVolume", "0.8")]
        )
    }

    func testTappingRepeatAsksCoreForRepeatAllAndTheButtonReadsAll() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let button = try await player.screen.element(.button("Repeat"))
        XCTAssertEqual(button.value, "Off")
        let over = try await player.screen.performing(
            .setRepeat,
            settling: "Repeat to read All",
            until: { player.screen.find(.button("Repeat"))?.value == "All" }
        ) {
            try await player.screen.activate(button)
            try await player.untilCalled("setRepeatMode")
            player.library.handle.deliverQueueStatus(.fake(repeatMode: .context))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(player.calls.contains("setRepeatMode(context)"), "\(player.calls)")
    }

    func testPullingTheFullPlayerDownClosesIt() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let before = player.library.line.calls.all
        let over = try await player.screen.performing(
            .closeFullPlayer,
            settling: "the full player to close",
            until: { player.screen.find(HostedScreen.fullPlayerQueue) == nil }
        ) {
            try await player.screen.pullFullPlayer(player.screen.window.bounds.height * 0.65)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(player.screen.find(HostedScreen.miniPlayer))
        XCTAssertEqual(player.library.line.calls.all, before)
    }

    func testTappingMoreOpensTheTrackMenu() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let more = try await player.screen.element(.button("More"))
        let over = try await player.screen.performing(
            .openTrackMenu,
            settling: "the menu to show its lines",
            until: { player.screen.find(.button("Add to queue")) != nil }
        ) {
            try await player.screen.activate(more)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        try await player.screen.closeMenu()
    }

    func testTappingPlayOnOpensTheSheetOfReceivers() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true, castEnabled: true)
        let playOn = try await player.screen.element(.button("Play on…"))
        let over = try await player.screen.performing(
            .openPlayOn,
            settling: "the sheet to show",
            until: { player.screen.find(.any(containing: "Kitchen")) != nil }
        ) {
            try await player.screen.activate(playOn)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            player.calls.contains { $0.hasPrefix("startCastDiscovery") },
            "\(player.calls)"
        )
    }
}

/// A library over the fake core that is playing or paused on a track, with
/// the full player open when the test asks.
@MainActor
struct PlayerFixture {
    static let title = "First Song"
    static let track = FakePlaybackState.track(title)

    let library: FakeLibrary
    let screen: HostedScreen

    /// The calls the screens made, as the line records them.
    var calls: Calls { Calls(all: library.line.calls.all.map(\.description)) }

    struct Calls: CustomStringConvertible {
        let all: [String]
        func contains(_ call: String) -> Bool { all.contains(call) }
        func contains(where test: (String) -> Bool) -> Bool { all.contains(where: test) }
        var description: String { all.joined(separator: ", ") }
    }

    /// Returns once the screen made a call named `name` on the fake core.
    func untilCalled(_ name: String) async throws {
        try await screen.untilSettled("\(name) to reach the core") {
            calls.contains { $0.hasPrefix(name) }
        }
    }

    /// Opens the queue sheet from the full player, at its full height.
    func openQueue() async throws {
        try await screen.settledTap(HostedScreen.fullPlayerQueue)
        try expandQueue()
    }

    func expandQueue() throws {
        let sheet = try XCTUnwrap(
            screen.window.presentedControllers.last?.sheetPresentationController
        )
        sheet.selectedDetentIdentifier = .large
    }

    static func open(
        for test: HostedTestCase,
        playing: Bool = false,
        fullPlayer: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        playingFrom: [BridgeQueueEntry] = [],
        clock: ShownClock? = nil
    ) async throws -> PlayerFixture {
        let library = FakeLibrary(
            config: .fake(castEnabled: castEnabled),
            castReceivers: castEnabled ? [FakePlaybackState.receiver("Kitchen")] : nil
        )
        library.handle.fakePlayback.upcoming = playingFrom
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            clock: clock,
            for: test
        )
        library.handle.deliverPlayback(playing ? .fakePlaying(track) : .fakePaused(track))
        library.handle.deliverTimeline(FakePlaybackState.timeline(of: track, positionMs: 30_000))
        library.handle.deliverQueueStatus(
            .fake(
                upNextCount: UInt32(upNext.count),
                hasContext: !playingFrom.isEmpty,
                sourceTitle: playingFrom.isEmpty ? nil : FakePlaybackState.album
            )
        )
        library.handle.deliverUpNext(upNext)
        try await screen.untilSettled("the mini player to show \(title)") {
            screen.find(HostedScreen.miniPlayer) != nil
        }
        if fullPlayer {
            try await screen.tap(HostedScreen.miniPlayer)
            try await screen.untilSettled("the full player to show") {
                screen.find(HostedScreen.fullPlayerQueue) != nil
            }
        }
        return PlayerFixture(library: library, screen: screen)
    }
}

/// The queue sheet over a fake core that holds an up next and a playing from
/// lane. Each test performs one interaction as the person does, waits until
/// the app has settled, reads the budget check before it reads the window's
/// accessibility tree, then checks what the screen shows and the call it made.
///
/// Spec, §7.2: the queue lists Now playing, Up next and Playing from; a row
/// skips to its track, its menu removes it, and a lifted row moves.
@MainActor
final class QueueInteractionTests: HostedTestCase {
    private func queueRow(_ title: String) -> HostedQuery {
        .button(
            starting: "\(title), \(FakePlaybackState.artist), \(FakePlaybackState.album)"
        )
    }

    private static let tail = ["Third Song", "Fourth Song", "Fifth Song"]

    private func playerWithQueue(
        upNext: [BridgeQueueEntry] = [FakePlaybackState.entry("Second Song")],
        playingFrom: [String] = QueueInteractionTests.tail
    ) async throws -> PlayerFixture {
        try await PlayerFixture.open(
            for: self,
            fullPlayer: true,
            upNext: upNext,
            playingFrom: playingFrom.map(FakePlaybackState.entry)
        )
    }

    private func openQueue(
        upNext: [BridgeQueueEntry] = [FakePlaybackState.entry("Second Song")],
        playingFrom: [String] = QueueInteractionTests.tail
    ) async throws -> PlayerFixture {
        let player = try await playerWithQueue(upNext: upNext, playingFrom: playingFrom)
        try await player.openQueue()
        return player
    }

    func testTappingTheQueueOpensItsLanes() async throws {
        let player = try await playerWithQueue()
        let queue = try await player.screen.element(HostedScreen.fullPlayerQueue)
        let over = try await player.screen.performing(
            .openQueue,
            settling: "the queue to show its lanes",
            until: { player.screen.find(.text("Now playing")) != nil }
        ) {
            try await player.screen.activate(queue)
        }
        XCTAssertEqual(
            player.library.calls(startingWith: "subscribeUpcomingCount"),
            [RecordedCall("subscribeUpcomingCount", "false")]
        )
        // The read's last row is the last one that fits on the screen, and a
        // phone's screen is taller than the app's window on a Mac.
        let views = player.library.calls(startingWith: "subscribeUpcomingView")
        XCTAssertEqual(views.count, 1)
        XCTAssertEqual(views.first?.arguments.hasPrefix("false, 0, "), true)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(player.screen.find(.text("Up next")))
        XCTAssertNotNil(player.screen.find(.text("Playing from · \(FakePlaybackState.album)")))
        XCTAssertNotNil(player.screen.find(queueRow("Second Song")))
        try player.expandQueue()
        try await player.screen.untilSettled("the expanded queue to show Fifth Song") {
            player.screen.find(queueRow("Fifth Song")) != nil
        }
    }

    func testTappingAQueueRowSkipsToItsTrack() async throws {
        let player = try await openQueue()
        let row = queueRow("Third Song")
        let third = FakePlaybackState.track("Third Song")
        let over = try await player.screen.performing(
            .skipToQueueRow,
            settling: "the queue to close on Third Song playing",
            until: {
                let shown = player.screen.elements
                return shown.contains(where: HostedQuery.any(starting: "Third Song").matches)
                    && !shown.contains(where: HostedQuery.text("Up next").matches)
            }
        ) {
            try await player.screen.tap(row)
            try await player.untilCalled("skipToEntry")
            player.library.handle.fakePlayback.owePlaybackValues(.fakePlaying(third))
            player.library.handle.fakePlayback.oweUpcoming([
                FakePlaybackState.entry("Fourth Song"), FakePlaybackState.entry("Fifth Song"),
            ])
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            player.calls.contains("skipToEntry(\(FakePlaybackState.entry("Third Song").entryId))"),
            "\(player.calls)"
        )
    }

    func testChoosingRemoveFromQueueRemovesTheRow() async throws {
        let player = try await openQueue()
        let row = queueRow("Fourth Song")
        try await player.screen.openMenu(ofRow: row)
        let over = try await player.screen.performing(
            .removeFromQueue,
            settling: "the queue to show no Fourth Song",
            until: { player.screen.find(row) == nil }
        ) {
            try await player.screen.tap(.button("Remove from queue"))
            try await player.untilCalled("removeEntry")
            player.library.handle.fakePlayback.oweUpcoming([
                FakePlaybackState.entry("Third Song"), FakePlaybackState.entry("Fifth Song"),
            ])
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            player.calls.contains("removeEntry(\(FakePlaybackState.entry("Fourth Song").entryId))"),
            "\(player.calls)"
        )
    }

    func testLiftingAQueueRowMovesItToAnotherRowsPlace() async throws {
        let player = try await openQueue(upNext: [])
        try await player.screen.untilSettled("the queue to expand")
        let fifth = queueRow("Fifth Song")
        let fourth = queueRow("Fourth Song")
        let source = try XCTUnwrap(player.screen.find(fifth))
        let target = try XCTUnwrap(player.screen.find(queueRow("Third Song")))
        let top = target.frame.minY
        let reorder = "reorderEntry"
        player.library.line.hold(call: reorder)
        let playback = player.library.handle.fakePlayback
        XCTAssertGreaterThan(source.frame.minY, top)
        let over = try await player.screen.performing(
            .moveQueueRow,
            settling: "the queue to shorten while the write waits"
        ) {
            try player.screen.moveRow(source, to: target)
            try await player.untilCalled(reorder)
            playback.owePlaybackValues(.fakePlaying(FakePlaybackState.track("Third Song")))
            playback.oweUpcomingCount(2)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let entry = FakePlaybackState.entry("Fifth Song")
        // Above Third Song, the first row of what's playing from.
        let gap = BridgeQueueGap.above(
            entryId: FakePlaybackState.entry("Third Song").entryId
        )
        XCTAssertEqual(
            player.library.calls(startingWith: reorder),
            [RecordedCall(reorder, "\(entry.entryId), \(gap)")]
        )

        func checkOrder(file: StaticString = #filePath, line: UInt = #line) throws {
            let shown = player.screen.elements
            let lifted = shown.filter(fifth.matches)
            XCTAssertEqual(lifted.count, 1, file: file, line: line)
            let moved = try XCTUnwrap(lifted.first, "Fifth Song", file: file, line: line)
            let next = try XCTUnwrap(
                shown.first(where: fourth.matches),
                "Fourth Song",
                file: file,
                line: line
            )
            XCTAssertEqual(moved.frame.minY, top, file: file, line: line)
            XCTAssertLessThan(moved.frame.minY, next.frame.minY, file: file, line: line)
        }
        try checkOrder()
        playback.oweUpcomingRows([
            FakePlaybackState.entry("Fourth Song"), FakePlaybackState.entry("Fifth Song"),
        ])
        try await player.screen.untilSettled("Third Song to start")
        try checkOrder()
        playback.oweUpcomingRows([
            FakePlaybackState.entry("Fifth Song"), FakePlaybackState.entry("Fourth Song"),
        ])
        try await player.screen.untilSettled("the reordered tracks to arrive")
        try checkOrder()
        XCTAssertTrue(player.library.line.handOnHeld(call: reorder))
        try await player.screen.untilSettled("the move to finish")
        try checkOrder()
    }
}

// MARK: - A drop after playback took a track

extension QueueInteractionTests {
    /// A queue with no up next and a fourth track in what's playing from, so
    /// that a slot keeps a track after playback takes one.
    private func openLongerQueue() async throws -> PlayerFixture {
        let player = try await openQueue(upNext: [], playingFrom: Self.tail + ["Sixth Song"])
        try await player.screen.untilSettled("the queue to expand")
        return player
    }

    private func playbackTakesThirdSong(_ player: PlayerFixture) async throws {
        let playback = player.library.handle.fakePlayback
        playback.owePlaybackValues(.fakePlaying(FakePlaybackState.track("Third Song")))
        playback.oweUpcomingCount(3)
        playback.oweUpcomingRows(
            ["Fourth Song", "Fifth Song", "Sixth Song"].map(FakePlaybackState.entry)
        )
        try await player.screen.untilSettled("Third Song to start")
    }

    /// The titles of the rows of the longer queue's tracks, top to bottom.
    private func shownTracks(_ screen: HostedScreen) -> [String] {
        let shown = screen.elements
        return (Self.tail + ["Sixth Song"])
            .flatMap { title in
                shown.filter(queueRow(title).matches).map { (title: title, top: $0.frame.minY) }
            }
            .sorted { $0.top < $1.top }
            .map(\.title)
    }

    func testADropMovesTheLiftedTrackAfterPlaybackTakesTheTrackAboveIt() async throws {
        let player = try await openLongerQueue()
        let fifth = queueRow("Fifth Song")
        let row = try XCTUnwrap(player.screen.find(fifth))
        let view = try player.screen.rowView(of: row)
        let lifted = try player.screen.liftRow(row)
        try await playbackTakesThirdSong(player)
        XCTAssertIdentical(
            try player.screen.rowView(of: XCTUnwrap(player.screen.find(fifth))),
            view,
            "Fifth Song's row keeps its view"
        )
        let target = try XCTUnwrap(player.screen.find(queueRow("Fourth Song")))
        let reorder = "reorderEntry"
        player.library.line.hold(call: reorder)
        let over = try await player.screen.performing(
            .moveQueueRow,
            settling: "the queue to show the drop"
        ) {
            try player.screen.dropRow(lifted, on: target)
            try await player.untilCalled(reorder)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let gap = BridgeQueueGap.above(
            entryId: FakePlaybackState.entry("Fourth Song").entryId
        )
        XCTAssertEqual(
            player.library.calls(startingWith: reorder),
            [RecordedCall(reorder, "\(FakePlaybackState.entry("Fifth Song").entryId), \(gap)")]
        )
        // Third Song is the playing track's row, above the lane.
        XCTAssertEqual(
            shownTracks(player.screen),
            ["Third Song", "Fifth Song", "Fourth Song", "Sixth Song"]
        )
    }

    func testADropOfTheTrackPlaybackTookSendsItAndShowsTheStoredRows() async throws {
        let player = try await openLongerQueue()
        let row = try XCTUnwrap(player.screen.find(queueRow("Third Song")))
        let lifted = try player.screen.liftRow(row)
        try await playbackTakesThirdSong(player)
        let target = try XCTUnwrap(player.screen.find(queueRow("Fifth Song")))
        let reorder = "reorderEntry"
        player.library.line.hold(call: reorder)
        let over = try await player.screen.performing(
            .moveQueueRow,
            settling: "the queue to show the drop"
        ) {
            try player.screen.dropRow(lifted, on: target)
            try await player.untilCalled(reorder)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let gap = BridgeQueueGap.between(
            above: FakePlaybackState.entry("Fifth Song").entryId,
            below: FakePlaybackState.entry("Sixth Song").entryId
        )
        XCTAssertEqual(
            player.library.calls(startingWith: reorder),
            [RecordedCall(reorder, "\(FakePlaybackState.entry("Third Song").entryId), \(gap)")]
        )
        XCTAssertEqual(
            shownTracks(player.screen),
            ["Third Song", "Fourth Song", "Fifth Song", "Third Song", "Sixth Song"]
        )
        XCTAssertTrue(player.library.line.handOnHeld(call: reorder))
        try await player.screen.untilSettled("the move to finish")
        XCTAssertEqual(
            shownTracks(player.screen),
            ["Third Song", "Fourth Song", "Fifth Song", "Sixth Song"]
        )
    }
}
