import BaeKit
import FakeCore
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
            try await player.untilCalled("setVolume")
            // The first write has returned, but the level read has yet to answer.
            try await player.screen.adjust("Volume", up: false)
            try await player.screen.untilSettled("both adjustments to reach playback") {
                player.library.calls(startingWith: "setVolume").count == 2
            }
            player.library.handle.fakePlayback.owePlaybackValues(
                .fakePaused(PlayerFixture.track, volume: 0.8)
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            player.library.calls(startingWith: "setVolume"),
            [RecordedCall("setVolume", "0.9"), RecordedCall("setVolume", "0.8")]
        )
        XCTAssertEqual(player.screen.find(.any(starting: "Volume"))?.value, "80%")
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

    static func open(
        for test: HostedTestCase,
        playing: Bool = false,
        fullPlayer: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        playingFrom: [BridgeQueueEntry] = []
    ) async throws -> PlayerFixture {
        let library = FakeLibrary(
            config: .fake(castEnabled: castEnabled),
            castReceivers: castEnabled ? [FakePlaybackState.receiver("Kitchen")] : nil
        )
        library.handle.fakePlayback.upcoming = playingFrom
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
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

    private func playerWithQueue(
        upNext: [BridgeQueueEntry] = [FakePlaybackState.entry("Second Song")]
    ) async throws -> PlayerFixture {
        try await PlayerFixture.open(
            for: self,
            fullPlayer: true,
            upNext: upNext,
            playingFrom: [
                FakePlaybackState.entry("Third Song"),
                FakePlaybackState.entry("Fourth Song"),
                FakePlaybackState.entry("Fifth Song"),
            ]
        )
    }

    private func openQueue(
        upNext: [BridgeQueueEntry] = [FakePlaybackState.entry("Second Song")]
    ) async throws -> PlayerFixture {
        let player = try await playerWithQueue(upNext: upNext)
        try await player.screen.settledTap(HostedScreen.fullPlayerQueue)
        try expandQueue(player.screen)
        return player
    }

    private func expandQueue(_ screen: HostedScreen) throws {
        let sheet = try XCTUnwrap(
            screen.window.presentedControllers.last?.sheetPresentationController
        )
        sheet.selectedDetentIdentifier = .large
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
        XCTAssertEqual(
            player.library.calls(startingWith: "subscribeUpcomingView"),
            [RecordedCall("subscribeUpcomingView", "false, 0, 6")]
        )
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(player.screen.find(.text("Up next")))
        XCTAssertNotNil(player.screen.find(.text("Playing from · \(FakePlaybackState.album)")))
        XCTAssertNotNil(player.screen.find(queueRow("Second Song")))
        try expandQueue(player.screen)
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
                player.screen.find(.any(starting: "Third Song")) != nil
                    && player.screen.find(.text("Up next")) == nil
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

    func testTheDroppedTrackKeepsItsPlaceAsPlaybackAdvances() async throws {
        let player = try await openQueue(upNext: [])
        try await player.screen.untilSettled("the queue to expand")
        let fifth = queueRow("Fifth Song")
        let fourth = queueRow("Fourth Song")
        let source = try XCTUnwrap(player.screen.find(fifth))
        let target = try XCTUnwrap(player.screen.find(queueRow("Third Song")))
        let top = target.frame.minY
        let reorder = "reorderEntry"
        player.library.line.hold(call: reorder)
        try player.screen.moveRow(source, to: target)
        try await player.untilCalled(reorder)

        func checkOrder(file: StaticString = #filePath, line: UInt = #line) throws {
            let moved = try XCTUnwrap(player.screen.find(fifth), file: file, line: line)
            let next = try XCTUnwrap(player.screen.find(fourth), file: file, line: line)
            XCTAssertEqual(moved.frame.minY, top)
            XCTAssertLessThan(moved.frame.minY, next.frame.minY)
        }
        try checkOrder()
        let playback = player.library.handle.fakePlayback
        playback.owePlaybackValues(.fakePlaying(FakePlaybackState.track("Third Song")))
        playback.oweUpcoming([
            FakePlaybackState.entry("Fourth Song"), FakePlaybackState.entry("Fifth Song"),
        ])
        try await player.screen.untilSettled("Third Song to start")
        try checkOrder()
        playback.oweUpcoming([
            FakePlaybackState.entry("Fifth Song"), FakePlaybackState.entry("Fourth Song"),
        ])
        try await player.screen.untilSettled("the reordered tracks to arrive")
        try checkOrder()
        XCTAssertTrue(player.library.line.handOnHeld(call: reorder))
        try await player.screen.untilSettled("the move to finish")
        try checkOrder()
    }

    func testLiftingAQueueRowMovesItToAnotherRowsPlace() async throws {
        let player = try await openQueue(upNext: [])
        let fifth = queueRow("Fifth Song")
        let third = queueRow("Third Song")
        try await player.screen.untilSettled("the queue to expand")
        let source = try XCTUnwrap(player.screen.find(fifth))
        let target = try XCTUnwrap(player.screen.find(third))
        let top = target.frame.minY
        XCTAssertGreaterThan(source.frame.minY, top)
        let reorder = "reorderEntry"
        player.library.line.hold(call: reorder)
        let over = try await player.screen.performing(
            .moveQueueRow,
            settling: "the queue to show Fifth Song above Third Song"
        ) {
            try player.screen.moveRow(source, to: target)
            try await player.untilCalled(reorder)
            player.library.handle.fakePlayback.oweUpcoming(
                ["Fifth Song", "Third Song", "Fourth Song"].map { FakePlaybackState.entry($0) }
            )
            try await player.screen.untilSettled("the reordered tracks to arrive")
            XCTAssertTrue(player.library.line.handOnHeld(call: reorder))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let entry = FakePlaybackState.entry("Fifth Song")
        XCTAssertEqual(
            player.library.calls(startingWith: reorder),
            [RecordedCall(reorder, "\(entry.entryId), context, 0")]
        )
        let moved = try XCTUnwrap(player.screen.find(fifth))
        let other = try XCTUnwrap(player.screen.find(third))
        XCTAssertEqual(moved.frame.minY, top)
        XCTAssertLessThan(moved.frame.minY, other.frame.minY)
    }
}
