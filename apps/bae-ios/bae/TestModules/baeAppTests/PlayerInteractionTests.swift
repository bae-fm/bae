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
final class PlayerInteractionTests: XCTestCase {
    func testTappingTheMiniPlayersTrackOpensTheFullPlayer() async throws {
        let player = try await PlayerFixture.open(for: self)
        let track = try await player.screen.element(HostedScreen.miniPlayer)
        let over = try await player.screen.counting("opening the full player") {
            try track.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the full player to show") {
                player.screen.find(HostedScreen.fullPlayerQueue) != nil
            }
            return WorkBudgets.overBudget(.openFullPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await player.screen.element(.any(starting: PlayerFixture.title))
        _ = try await player.screen.element(.button("Play"))
        _ = try await player.screen.element(.button("Previous"))
        _ = try await player.screen.element(.button("Next"))
    }

    func testTappingTheMiniPlayersPlayResumesPlaybackAndItShowsPause() async throws {
        let player = try await PlayerFixture.open(for: self)
        let play = try await player.screen.element(.button("Play"))
        let over = try await player.screen.counting("resuming from the mini player") {
            try play.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains("resume")
            }
            player.library.handle.deliverPlayback(.fakePlaying(PlayerFixture.track))
            try await player.screen.untilSettled("the bar to show Pause") {
                player.screen.find(.button("Pause")) != nil
            }
            return WorkBudgets.overBudget(.resumeFromMiniPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(player.screen.find(.button("Play")))
    }

    func testTappingTheMiniPlayersNextAsksCoreForTheNextTrack() async throws {
        let player = try await PlayerFixture.open(for: self)
        let next = try await player.screen.element(.button("Next"))
        let over = try await player.screen.counting("skipping from the mini player") {
            try next.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains("nextTrack")
            }
            return WorkBudgets.overBudget(.nextFromMiniPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingPauseInTheFullPlayerPausesPlaybackAndItShowsPlay() async throws {
        let player = try await PlayerFixture.open(for: self, playing: true, fullPlayer: true)
        let pause = try await player.screen.element(.button("Pause"))
        let over = try await player.screen.counting("pausing in the full player") {
            try pause.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains("pause")
            }
            player.library.handle.deliverPlayback(.fakePaused(PlayerFixture.track))
            try await player.screen.untilSettled("the player to show Play") {
                player.screen.find(.button("Play")) != nil
            }
            return WorkBudgets.overBudget(.pauseInFullPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingNextInTheFullPlayerAsksCoreForTheNextTrack() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let next = try await player.screen.element(.button("Next"))
        let over = try await player.screen.counting("skipping in the full player") {
            try next.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains("nextTrack")
            }
            return WorkBudgets.overBudget(.nextInFullPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingPreviousInTheFullPlayerAsksCoreForThePreviousTrack() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let previous = try await player.screen.element(.button("Previous"))
        let over = try await player.screen.counting("going back in the full player") {
            try previous.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains("previousTrack")
            }
            return WorkBudgets.overBudget(.previousInFullPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testAdjustingThePositionLineSeeksAStepIntoTheTrack() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let over = try await player.screen.counting("seeking in the full player") {
            try await player.screen.adjust("Position", up: true)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains { $0.hasPrefix("seekByRatio") }
            }
            return WorkBudgets.overBudget(.seekInFullPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testAdjustingTheVolumeSetsItAStepLower() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let over = try await player.screen.counting("setting the volume") {
            try await player.screen.adjust("Volume", up: false)
            try await player.screen.untilSettled("the volume to reach the core") {
                player.calls.contains { $0.hasPrefix("setVolume(") }
            }
            return WorkBudgets.overBudget(.setVolume, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(player.calls.contains("setVolume(0.9)"), "\(player.calls)")
    }

    func testTappingRepeatAsksCoreForRepeatAllAndTheButtonReadsAll() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let button = try await player.screen.element(.button("Repeat"))
        XCTAssertEqual(button.value, "Off")
        let over = try await player.screen.counting("turning repeat on") {
            try button.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the call to reach the core") {
                player.calls.contains { $0.hasPrefix("setRepeatMode") }
            }
            player.library.handle.deliverQueueStatus(.fake(repeatMode: .context))
            try await player.screen.untilSettled("Repeat to read All") {
                player.screen.find(.button("Repeat"))?.value == "All"
            }
            return WorkBudgets.overBudget(.setRepeat, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(player.calls.contains("setRepeatMode(context)"), "\(player.calls)")
    }

    func testPullingTheFullPlayerDownClosesIt() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let over = try await player.screen.counting("pulling the full player down") {
            try await player.screen.pullFullPlayer(400)
            try await player.screen.untilSettled("the full player to close") {
                player.screen.find(HostedScreen.fullPlayerQueue) == nil
            }
            return WorkBudgets.overBudget(.closeFullPlayer, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await player.screen.element(HostedScreen.miniPlayer)
    }

    func testTappingMoreOpensTheTrackMenu() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true)
        let more = try await player.screen.element(.button("More"))
        let over = try await player.screen.counting("opening the track menu") {
            try more.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the menu to show its lines") {
                player.screen.find(.button("Add to queue")) != nil
            }
            return WorkBudgets.overBudget(.openTrackMenu, counter: player.screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        try await player.screen.closeMenu()
    }

    func testTappingPlayOnOpensTheSheetOfReceivers() async throws {
        let player = try await PlayerFixture.open(for: self, fullPlayer: true, castEnabled: true)
        let playOn = try await player.screen.element(.button("Play on…"))
        let over = try await player.screen.counting("opening the Play on sheet") {
            try playOn.activate(menus: player.screen.menus)
            try await player.screen.untilSettled("the sheet to show") {
                player.screen.find(.any(containing: "Kitchen")) != nil
            }
            return WorkBudgets.overBudget(.openPlayOn, counter: player.screen.work)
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

    static func open(
        for test: XCTestCase,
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
        library.handle.deliverTimeline(FakePlaybackState.timeline(of: track))
        library.handle.deliverQueueStatus(
            .fake(upNextCount: UInt32(upNext.count), hasContext: !playingFrom.isEmpty)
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
/// accessibility tree, then checks the call the screen made.
///
/// Spec, §7.2: the queue lists Now playing, Up next and Playing from; a row
/// skips to its track, its menu removes it, and a lifted row moves.
@MainActor
final class QueueInteractionTests: XCTestCase {
    private func queueRow(_ title: String) -> HostedQuery {
        .button(
            starting: "\(title), \(FakePlaybackState.artist), \(FakePlaybackState.album)"
        )
    }

    private func openQueue() async throws -> PlayerFixture {
        let player = try await PlayerFixture.open(
            for: self,
            fullPlayer: true,
            upNext: [FakePlaybackState.entry("Second Song")],
            playingFrom: [
                FakePlaybackState.entry("Third Song"),
                FakePlaybackState.entry("Fourth Song"),
                FakePlaybackState.entry("Fifth Song"),
            ]
        )
        let over = try await player.screen.performing(
            .openQueue,
            settling: "the queue to show its lanes",
            until: { player.screen.find(.text("Now playing")) != nil }
        ) {
            try await player.screen.tap(HostedScreen.fullPlayerQueue)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let sheet = try XCTUnwrap(
            player.screen.window.presentedControllers.last?.sheetPresentationController
        )
        sheet.selectedDetentIdentifier = .large
        return player
    }

    func testTappingTheQueueOpensItsLanes() async throws {
        let player = try await openQueue()
        _ = try await player.screen.element(.text("Up next"))
        _ = try await player.screen.element(queueRow("Second Song"))
        _ = try await player.screen.element(queueRow("Fifth Song"))
    }

    func testTappingAQueueRowSkipsToItsTrack() async throws {
        let player = try await openQueue()
        let row = queueRow("Third Song")
        let over = try await player.screen.performing(
            .skipToQueueRow,
            settling: "the call to reach the core",
            until: { player.calls.contains { $0.hasPrefix("skipToEntry") } }
        ) {
            try await player.screen.tap(row)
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
            settling: "the call to reach the core",
            until: { player.calls.contains { $0.hasPrefix("removeEntry") } }
        ) {
            try await player.screen.tap(.button("Remove from queue"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            player.calls.contains("removeEntry(\(FakePlaybackState.entry("Fourth Song").entryId))"),
            "\(player.calls)"
        )
    }

    func testLiftingAQueueRowMovesItToAnotherRowsPlace() async throws {
        let player = try await openQueue()
        let fifth = queueRow("Fifth Song")
        let third = queueRow("Third Song")
        _ = try await player.screen.element(fifth)
        _ = try await player.screen.element(third)
        let over = try await player.screen.performing(
            .moveQueueRow,
            settling: "the call to reach the core",
            until: { player.calls.contains { $0.hasPrefix("reorderEntry") } }
        ) {
            try await player.screen.moveRow(fifth, to: third)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            player.calls.contains {
                $0.hasPrefix("reorderEntry(\(FakePlaybackState.entry("Fifth Song").entryId)")
            },
            "\(player.calls)"
        )
    }
}
