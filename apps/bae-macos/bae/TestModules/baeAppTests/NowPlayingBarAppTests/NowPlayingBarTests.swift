import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import NowPlaying
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the now playing bar shows, its Queue button's drop and badge, and what
/// a new playback line renders.
@MainActor
@Suite("Now playing bar", .serialized)
struct NowPlayingBarTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("A failed read of the queue's status leaves the playing track")
    func aFailedReadOfTheQueueStatusKeepsThePlayingTrack() async throws {
        try await Fixture.open { playback, run, _ in
            playback.queueStatus.owe(
                failure: BridgeError.Diagnostic(
                    category: .database,
                    detail: "queue status read closed"
                )
            )
            try await run.settled()
            #expect(try run.isPlaying(Fixture.current.display.title))

            // The queue says that the read failed.
            run.target.uiStore.openSidePane(.queue)
            try await run.settled()
            #expect(try run.lists("Could not read your library"))
        }
    }

    @Test("A volume that core refuses shows why, at the stored level")
    func aFailedVolumeWriteIsReportedAndShown() async throws {
        try await Fixture.open { playback, run, line in
            playback.volumeWriteFailure.change {
                $0 = .Diagnostic(
                    category: .internal,
                    detail: "the store is full"
                )
            }
            try await releaseVolume(in: run, on: line) { control in
                #expect(
                    run.app.reportedBugs.operations == ["set the volume"]
                )
                #expect(run.target.uiStore.lastError != nil)
                #expect(control.accessibilityValue() as? Int == 25)
            }
        }
    }

    @Test("A volume that the database cannot store shows why, and is no bug")
    func aVolumeTheDatabaseCannotStoreIsShownAndIsNoBug() async throws {
        try await Fixture.open { playback, run, line in
            playback.volumeWriteFailure.change { $0 = Self.fullDisk }
            try await releaseVolume(in: run, on: line) { control in
                #expect(run.app.reportedBugs.operations.isEmpty)
                #expect(
                    run.target.uiStore.lastError?.detail == "the disk is full"
                )
                #expect(control.accessibilityValue() as? Int == 25)
            }
        }
    }

    @Test("A mute that the database cannot store shows why, and is no bug")
    func aMuteTheDatabaseCannotStoreIsShownAndIsNoBug() async throws {
        try await Fixture.open { playback, run, _ in
            playback.muteWriteFailure.change { $0 = Self.fullDisk }
            try run.click(at: try run.middle(of: "Mute"))
            try await run.settled("the failure to show") {
                run.target.uiStore.lastError != nil
            }
            #expect(run.app.reportedBugs.operations.isEmpty)
            #expect(run.target.uiStore.lastError?.detail == "the disk is full")
            #expect(try run.element(named: "Mute", as: .button) != nil)
        }
    }

    private static let fullDisk = BridgeError.Diagnostic(
        category: .database,
        detail: "the disk is full"
    )

    @Test("A volume write that the library's close ends reports no bug")
    func aVolumeWriteEndedByTheCloseIsNoBug() async throws {
        let logged = LogCapture()

        try await LogCapture.$current.withValue(logged) {
            try await Fixture.open { playback, run, line in
                playback.volumeWriteFailure.change { $0 = .ShuttingDown }
                try await releaseVolume(in: run, on: line) { _ in
                    #expect(run.app.reportedBugs.operations.isEmpty)
                    #expect(run.target.uiStore.lastError == nil)
                }
            }
        }

        // The write's end reached the capture, so the capture saw its task.
        #expect(
            logged.lines.contains {
                $0.contains("set the volume failed, with nothing to show")
            },
            "\(logged.lines)"
        )
        #expect(
            !logged.lines.contains { $0.hasPrefix("error ") },
            "\(logged.lines)"
        )
    }

    @Test("A new playing position runs no body of the bar but the seek bar")
    func aNewPlaybackLineRendersNoPartOfTheBarButTheSeekBar() async throws {
        try await Fixture.open { playback, run, _ in
            run.window.layoutIfNeeded()
            try await run.settled()
            run.viewWork.startInteraction()
            playback.timeline.owe(
                Fixture.line(for: Fixture.current, at: 60_000)
            )
            try await run.settled()
            let ran = run.viewWork.allWork.filter { $0.value.bodies > 0 }
            #expect(Set(ran.keys) == ["PlaybackProgressView"])
            #expect(try run.lists("1:00"))
        }
    }

    @Test("A right click on the playing track opens the track's menu")
    func aRightClickOpensThePlayingTracksMenu() async throws {
        try await Fixture.open { _, run, line in
            try await run.withKeyFocus {
                let button = try #require(
                    try run.element(
                        startingWith:
                            "Now playing, \(Fixture.current.display.title)",
                        as: .button
                    )
                )
                try await run.checkPlaybackInteraction(
                    .playback(.openNowPlayingMenu),
                    on: line,
                    perform: {
                        try run.rightClick(at: run.frame(of: button).center)
                        try await run.settled("the track's menu to open") {
                            OpenMenu.lines() != nil
                        }
                    },
                    shows: {
                        #expect(OpenMenu.line("Add to queue") != nil)
                        #expect(OpenMenu.line("Play") == nil)
                        #expect(OpenMenu.line("Remove from queue") == nil)
                    }
                )
                try run.key(.escape)
                try await run.settled("the track's menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("Albums picked last to first are queued in the library's order")
    func albumsPickedInReverseDropInTheLibrarysOrder() async throws {
        let albums = Array(GridLibraryFixture.albums[1...2])
        let picked = albums.reversed().map(\.album.id)
        // What core answers: the albums' tracks in the grid's order.
        let ordered = albums.flatMap {
            $0.page.trackList.trackGroups.flatMap(\.tracks).map(\.id)
        }
        try await GridWindow.openFake(
            .landscape,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                albumTrackIds: ordered
            ),
            // The badge's time stands still, so its going is no part of the
            // drop's work.
            debounceClock: ManualClock()
        ) { run in
            let queue = try run.control("Queue")
            let over = try await run.overBudget(
                .queueAndPlaylists(.dropAlbumsOnQueueButton),
                settling: "the albums to be queued",
                until: { !run.calls("addToQueue").isEmpty }
            ) {
                try FakeDrag.drop(
                    AlbumDragPayload.encode(picked),
                    on: queue,
                    in: run.window
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            let choices: [BridgeTrackChoice] = [.albums(albumIds: picked)]
            #expect(
                run.calls("trackIdsOfChoices") == [
                    "\(choices), \(GridLibraryFixture.newestFirst), false"
                ]
            )
            #expect(run.calls("addToQueue") == ["\(ordered)"])
        }
    }

    @Test("A pause between sides shows its prompt until the prompt closes")
    func anEndedSideShowsTheArtistUntilItsPromptCloses() async throws {
        try await Fixture.open { playback, run, _ in
            let display = Fixture.current.display
            let artist = try #require(display.artistLine).text
            func named(_ line: String) -> String {
                "Now playing, \(display.title) by \(line)"
            }
            let prompt = BridgeSidePausePrompt(
                id: "side-a",
                ended: .sided(sideLetter: "A"),
                countdown: nil
            )
            playback.oweState(
                .paused(
                    track: .fake(Fixture.current),
                    reason: .sideEnded(prompt: prompt)
                )
            )
            try await run.settled()
            #expect(
                try run.element(named: named(artist), as: .button) != nil
            )

            run.target.playbackStore.dismissSidePausePrompt(prompt)
            try await run.settled()
            #expect(
                try run.element(named: named("Side A ended"), as: .button)
                    != nil
            )
        }
    }

    @Test("With Play on other devices off, the bar has no Play on button")
    func castingOffInSettingsLeavesNoPlayOnControl() async throws {
        try await Fixture.open(castEnabled: false) { _, run, _ in
            #expect(
                !run.buttonNames().contains { $0.hasPrefix("Play on") },
                "\(run.buttonNames())"
            )
            let queue = try run.element(named: "Queue", as: .button)
            #expect(queue != nil)
        }
    }

    @Test("A press on a playing track that the library lost opens nothing")
    func aPressOnARemovedTrackDoesNothing() async throws {
        try await Fixture.open { playback, run, line in
            playback.oweState(
                .playing(
                    track: .fake(Fixture.current, shows: .removed)
                )
            )
            run.target.uiStore.activeSection = .importing
            try await run.settled()
            let button = try #require(
                try run.element(
                    startingWith: "Removed from library",
                    as: .button
                )
            )
            let reveals = RecordedReveals(of: run.target.uiStore)
            try await run.checkPlaybackInteraction(
                .playback(.goToNowPlaying),
                on: line,
                perform: {
                    try run.click(at: run.frame(of: button).center)
                },
                shows: { () throws in
                    #expect(reveals.requests.isEmpty)
                    #expect(run.target.uiStore.selectedAlbumId == nil)
                    #expect(run.target.uiStore.activeSection == .importing)
                    #expect(run.app.reportedBugs.operations.isEmpty)
                    #expect(run.target.uiStore.lastError == nil)
                }
            )
        }
    }
}

extension NowPlayingBarTests {
    /// Releases the volume slider of `run` at its middle, and checks `shows`,
    /// given the slider, once core received the volume.
    private func releaseVolume(
        in run: HarnessWindow,
        on line: OwedAnswers,
        shows: (VolumeSliderInput.Control) throws -> Void
    ) async throws {
        try await run.withKeyFocus {
            let control = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: VolumeSliderInput.Control.self)
            )
            let middle = control.convert(
                CGPoint(x: control.bounds.midX, y: control.bounds.midY),
                to: nil
            )
            let calls = line.calls
            let mark = calls.all.count
            try await run.checkPlaybackInteraction(
                .playback(.changePlaybackVolume),
                on: line
            ) {
                try HostedInput.track(
                    in: run.window,
                    at: middle,
                    draggedTo: middle,
                    releasedAt: middle
                )
                try await Wait.until("the volume write") {
                    calls.all.dropFirst(mark)
                        .contains { $0.name == "setVolume" }
                }
            } shows: { () throws in
                try shows(control)
            }
        }
    }
}

// MARK: - The bar alone

extension NowPlayingBarTests {
    @Test("In Hebrew the seek bar still runs from left to right")
    func theSeekBarKeepsItsOrderInHebrew() async throws {
        try await withBar(.rightToLeft) { _, host in
            let labels = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
            @MainActor
            func frame(of clock: String) throws -> NSRect {
                let label = try #require(
                    labels.first { $0.stringValue == clock },
                    "the bar shows \(labels.map { $0.stringValue })"
                )
                return label.convert(label.bounds, to: nil)
            }
            // The fixture's track is 1:42 into its 5:03.
            let elapsed = try frame(of: "1:42")
            let duration = try frame(of: "5:03")
            #expect(elapsed.maxX <= duration.minX, "\(elapsed) \(duration)")
        }
    }

    /// The fixture's bar in a window of its own, laid out in `direction`,
    /// whose Queue button's badge takes `adds` and keeps each number, because
    /// its clock stands still.
    private func withBar(
        _ direction: LayoutDirection,
        adds: PassthroughSubject<Int, Never> = PassthroughSubject(),
        _ body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        let size = NSSize(width: 1_200, height: 140)
        let bar = NowPlayingBarFixture.make(
            settings: PlaybackSettings(
                volume: 0.7,
                isMuted: false,
                repeatMode: .off
            ),
            queueAdds: adds.eraseToAnyPublisher()
        )
        try await AppHostedWindow.with(
            bar
                .environment(\.layoutDirection, direction)
                .environment(\.debounceClock, DebounceClock(ManualClock()))
                .frame(width: size.width, height: size.height),
            in: .stores,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try await body(window, host)
        }
    }
}

// MARK: - The Queue button's badge

extension NowPlayingBarTests {
    @Test("VoiceOver reads the badge until the badge starts to leave")
    func aScreenReaderHearsTheBadgeUntilItIsOnItsWayOut() async throws {
        try await withBadge { badge in
            try await badge.add(3)
            #expect(try badge.read() == ["3"])

            try await badge.clock.untilSleeps(begun: 1)
            badge.clock.advance(by: .milliseconds(1_399))
            try await badge.component.settle()
            #expect(try badge.read() == ["3"])

            badge.clock.advance(by: .milliseconds(1))
            try await badge.component.settle("the badge to start leaving") {
                try badge.read().isEmpty
            }
        }
    }

    @Test("A second add shows its number, and the badge goes after that one")
    func theBadgeStartsAgainOnANewNumberAndGoesAfterTheLast() async throws {
        try await withBadge { badge in
            try await badge.add(3)
            #expect(try badge.read() == ["3"])
            try await badge.clock.untilSleeps(begun: 1)
            badge.clock.advance(by: .milliseconds(1_000))

            try await badge.add(2)
            #expect(try badge.read() == ["2"])
            try await badge.clock.untilSleeps(begun: 2)
            // The first number's time passes, and the second's does not.
            badge.clock.advance(by: .milliseconds(1_000))
            try await badge.component.settle()
            #expect(try badge.read() == ["2"])

            badge.clock.advance(by: .milliseconds(400))
            try await badge.component.settle("the badge to go") {
                try badge.read().isEmpty
            }
        }
    }

    @Test("An add as the badge's time ends keeps its own number")
    func anAddAsTheTimeEndsKeepsItsNumber() async throws {
        try await withBadge { badge in
            try await badge.add(3)
            try await badge.clock.untilSleeps(begun: 1)
            // No await between the two, so the first wait has ended and its
            // task has not run again when the second add arrives.
            badge.clock.advance(by: .milliseconds(1_400))
            badge.adds.send(2)

            try await badge.clock.untilSleeps(begun: 2)
            try await badge.component.settle()
            #expect(try badge.read() == ["2"])
        }
    }

    @Test("In Hebrew the badge is at the Queue button's top left corner")
    func theQueuesBadgeIsAtItsLeftCornerInHebrew() async throws {
        let frames = try await queueAndBadge(.rightToLeft)
        // The badge stands out of the corner by the space it is offset by.
        #expect(
            frames.badge.minX == frames.queue.minX - ThemeSpace.compact,
            "\(frames)"
        )
        #expect(frames.badge.minY < frames.queue.minY, "\(frames)")
    }

    @Test("In English the badge is at the Queue button's top right corner")
    func theQueuesBadgeIsAtItsRightCornerInEnglish() async throws {
        let frames = try await queueAndBadge(.leftToRight)
        #expect(
            frames.badge.maxX == frames.queue.maxX + ThemeSpace.compact,
            "\(frames)"
        )
        #expect(frames.badge.minY < frames.queue.minY, "\(frames)")
    }

    /// The frames of the Queue button and of its badge, once three tracks
    /// are added.
    private func queueAndBadge(_ direction: LayoutDirection) async throws
        -> (queue: CGRect, badge: CGRect)
    {
        let adds = PassthroughSubject<Int, Never>()
        var frames: (queue: CGRect, badge: CGRect)?
        try await withBar(direction, adds: adds) { window, host in
            adds.send(3)
            try await SnapshotTestSupport.settle(host)
            let nodes =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the now playing bar"
                )
                .nodes
            let queue = try #require(
                nodes.first { $0.names.contains("Queue") }
            )
            let badge = try #require(
                nodes.first { $0.textWords == "3" },
                "\(nodes.compactMap(\.textWords))"
            )
            frames = (queue.frame, badge.frame)
        }
        return try #require(frames)
    }

    // MARK: - The badge alone

    /// The Queue button's badge alone, which waits on a clock the test moves.
    private struct Badge {
        let component: HostedComponent
        let adds: PassthroughSubject<Int, Never>
        let clock: ManualClock

        /// Adds `count` tracks, and returns once the badge shows them.
        @MainActor
        func add(_ count: Int) async throws {
            adds.send(count)
            try await component.settle("the badge to show \(count)") {
                try read() == ["\(count)"]
            }
        }

        /// The words a screen reader reads of the badge.
        @MainActor
        func read() throws -> [String] {
            try component.elements().compactMap(\.textWords)
        }
    }

    private func withBadge(
        _ body: @MainActor (Badge) async throws -> Void
    ) async throws {
        let adds = PassthroughSubject<Int, Never>()
        let clock = ManualClock()
        let size = NSSize(width: 100, height: 60)
        try await HostedComponent.hosting(
            QueueAddBadge(
                events: adds.eraseToAnyPublisher(),
                style: QueueAddBadgeStyle(fill: Theme.accent, offset: .zero)
            )
            .environment(\.debounceClock, DebounceClock(clock))
            .frame(width: size.width, height: size.height),
            size: size
        ) { component in
            try await body(
                Badge(component: component, adds: adds, clock: clock)
            )
        }
    }
}
