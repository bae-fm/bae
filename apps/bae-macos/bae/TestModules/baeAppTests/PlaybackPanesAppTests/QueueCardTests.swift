import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import PlaybackPanes
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The now-playing card at the top of the side pane's Queue tab.
///
/// Spec, §5.3: the card shows the playing track, its position and Play or
/// Pause, and a click elsewhere on it opens the playing album at the track;
/// for a track the library no longer has, a click on the card does nothing.
@MainActor
@Suite("Queue now-playing card", .serialized)
struct QueueCardTests {
    private typealias Fixture = PlaybackInteractionWindow

    private static let entries = (0..<2)
        .map { index in
            BridgeQueueEntry(
                entryId: "m\(index + 1)",
                track: Fixture.queueTrack(index)
            )
        }

    @Test("A card with an artist line ends under its position strip")
    func aCardWithAnArtistLineEndsUnderItsStrip() async throws {
        try await Fixture.open(pane: .queue) { _, run, _ in
            let card = try Self.card(in: run)
            let strip = try Self.strip(in: run)
            // The words are the taller column, so the card's padding is all
            // the space under its strip.
            #expect(
                abs(card.maxY - strip.maxY - ThemeSpace.group) < 1,
                "card \(card), strip \(strip)"
            )
        }
    }

    @Test("A card with no artist line is as tall as its cover and margins")
    func aCardWithoutAnArtistLineIsAsTallAsItsCover() async throws {
        var uncredited = Fixture.current
        uncredited.display.artistLine = nil
        try await Fixture.open(pane: .queue) { playback, run, _ in
            playback.oweNowPlaying(
                uncredited,
                playing: false,
                volume: 0.25,
                muted: false
            )
            try await run.settled()
            let credited = try #require(Fixture.current.display.artistLine)
            #expect(try !run.lists(credited.text))
            let card = try Self.card(in: run)
            #expect(
                abs(
                    card.height
                        - (ThemeSize.barArtwork + 2 * ThemeSpace.group)
                ) < 1,
                "card \(card)"
            )
        }
    }

    @Test("A new playing position runs no body of the card but its strip")
    func aNewPositionRendersOnlyTheCardsStrip() async throws {
        try await Fixture.open(upNext: Self.entries, pane: .queue) {
            playback,
            run,
            _ in
            let views = [
                "MacPlaybackQueueContainer", "MacPlaybackQueue",
                "PlayPauseControl", "NowPlayingStrip", "QueueLaneHeader",
                "QueueEntryRowView",
            ]
            // Each name is a view's that the window counts.
            _ = try views.map { try run.viewWork.bodies(of: $0) }
            run.viewWork.startInteraction()
            playback.timeline.owe(
                Fixture.line(for: Fixture.current, at: 60_000, seeks: 1)
            )
            try await run.settled()
            #expect(
                run.viewWork.bodyRuns.filter { views.contains($0.key) }
                    == ["NowPlayingStrip": 1]
            )
        }
    }

    @Test("A click on the card of a removed track does nothing")
    func aRemovedTrackHasNowhereToGo() async throws {
        try await Fixture.open(pane: .queue) { playback, run, _ in
            playback.owePlaybackValues(
                BridgePlaybackValues(
                    state: .paused(
                        track: BridgeNowPlayingTrack(
                            track: BridgePlayingTrack(
                                trackId: Fixture.current.trackId,
                                durationMs: Fixture.current.durationMs
                            ),
                            display: .removed
                        ),
                        reason: .manual
                    ),
                    volume: 0.25,
                    isMuted: false,
                    remote: .local,
                    failure: nil
                )
            )
            try await run.settled()
            #expect(try run.lists("Removed from library"))
            let reveals = RecordedReveals(of: run.target.uiStore)
            let point = try Self.card(in: run).center
            run.viewWork.startInteraction()
            try run.click(at: point)
            try await run.settled()
            #expect(run.viewWork.bodyRuns == [:])
            #expect(reveals.requests.isEmpty)
            #expect(run.target.uiStore.selectedAlbumId == nil)
            #expect(run.target.uiStore.lastError == nil)
        }
    }

    @Test("A right click on the card opens the playing track's menu")
    func aRightClickOnTheCardOpensTheTracksMenu() async throws {
        try await Fixture.open(pane: .queue) { _, run, line in
            try await run.withKeyFocus {
                let card = try Self.card(in: run)
                let reveals = RecordedReveals(of: run.target.uiStore)
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.openQueueCardMenu),
                    on: line,
                    perform: {
                        try run.rightClick(at: card.center)
                        try await run.settled("the track's menu to open") {
                            OpenMenu.line("Play next") != nil
                        }
                    },
                    shows: { () throws in
                        #expect(OpenMenu.line("Play next") != nil)
                        #expect(reveals.requests.isEmpty)
                    }
                )
                try run.key(.escape)
                try await run.settled("the menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("VoiceOver reads the card, then the heading and the rows under it")
    func aScreenReaderReadsTheCardThenTheLane() async throws {
        try await Fixture.open(
            playing: true,
            upNext: Self.entries,
            pane: .queue
        ) {
            _,
            run,
            _ in
            // On the Mac the card's button follows what the card shows.
            let current = Fixture.current.display
            let artist = try #require(current.artistLine).text
            let rows = Self.entries.map(\.track.display.title)
            let expected =
                [
                    "Now playing", current.title, artist,
                    "Pause", "Playback position", "Go to now playing",
                    "Up next", "Clear up next",
                ] + rows
            let card = try Self.card(in: run)
            let lastRow = try run.textFrame(rows[1])
            // The side pane from the card's top through the last row.
            let region = CGRect(
                x: card.minX,
                y: card.minY,
                width: card.width,
                height: lastRow.maxY - card.minY
            )
            let read = try run.nodes()
                .filter { region.contains(run.frame(of: $0).center) }
                .flatMap(run.words)
            #expect(read.filter(expected.contains) == expected, "\(read)")
        }
    }

    /// The card's button under its words and controls, which is the card
    /// without its outer margins.
    private static func card(in run: HarnessWindow) throws -> CGRect {
        let card = try #require(
            try run.element(named: "Go to now playing", as: .button),
            "the pane shows no now-playing card"
        )
        return run.frame(of: card)
    }

    /// The card's position strip, in points from the window's top left.
    private static func strip(in run: HarnessWindow) throws -> CGRect {
        let strip = try #require(
            run.window.contentView?
                .firstDescendant(ofType: ProgressStripNSView.self),
            "the card shows no position strip"
        )
        let frame = strip.convert(strip.bounds, to: nil)
        return CGRect(
            x: frame.minX,
            y: run.window.frame.height - frame.maxY,
            width: frame.width,
            height: frame.height
        )
    }
}
