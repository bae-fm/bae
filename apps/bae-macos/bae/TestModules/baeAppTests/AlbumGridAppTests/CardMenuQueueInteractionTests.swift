import AppKit
import BaeKit
import FakeCore
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person plays or queues an album from its card's menu, in a window of
/// the running app over a fake library. The fake supplies the tracks and
/// records the playback command.
///
/// Spec, §2.1: a grid card's menu offers Play, Add next and Add to queue. §9.4: the
/// queue button shows how many tracks an add put in Up next.
@MainActor
@Suite("Playing and queueing from a card's menu")
struct CardMenuQueueInteractionTests {
    @Test("Add to queue on a card's menu queues the album, and says so")
    func addToQueueOnACardsMenu() async throws {
        try await queueTheThirdAlbum(
            "Add to queue",
            as: .addAlbumToQueueFromCardMenu
        )
    }

    @Test("Add next on a card's menu queues the album next, and says so")
    func addNextOnACardsMenu() async throws {
        try await queueTheThirdAlbum(
            "Add next",
            as: .addAlbumNextFromCardMenu
        )
    }

    @Test("Play on a card's menu plays the album")
    func playOnACardsMenu() async throws {
        let page = GridLibraryFixture.albums[2]
        let track = try Self.firstTrack(of: page)
        try await GridWindow.openFake(
            .landscape,
            handle: try Self.playing(track, of: page)
        ) { run in
            let title = page.album.title
            let store = run.target.playbackStore

            let over = try await run.overBudget(
                .playAlbumFromCardMenu,
                settling: "the album to play",
                until: { store.nowPlaying.isPlaying }
            ) {
                try run.chooseFromCardMenu("Play", of: title)
            }

            // The now playing bar names a track of the chosen album.
            let shown = try #require(store.nowPlaying.display?.library)
            #expect(shown.albumId == page.album.id)
            #expect(
                run.buttonNames()
                    .contains(
                        "Now playing, \(shown.title) by \(shown.artistLine.text)"
                    ),
                "the window's buttons: \(run.buttonNames())"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            #expect(
                run.calls("releaseIdsInBrowseOrder") == [
                    "\(GridLibraryFixture.newestFirst), \([page.album.id]), false"
                ]
            )
            #expect(run.calls("playReleases") == ["\([page.release.id])"])
        }
    }

    @Test("The options button opens the card's menu, whose Play plays it")
    func theOptionsButtonOpensTheCardsMenu() async throws {
        let page = GridLibraryFixture.albums[2]
        try await GridWindow.openFake(
            .landscape,
            handle: try Self.playing(Self.firstTrack(of: page), of: page)
        ) { run in
            let card = try #require(run.recording.card(page.album.title))
            let content = try #require(run.window.contentView)
            let document = try #require(
                content.firstDescendant(ofType: AlbumGridDocumentView.self)
            )
            let tile = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? MacAlbumTile }
                    .first { $0.props.title == page.album.title }
            )
            let pointed = try #require(run.window as? PointerOutsideWindow)
            pointed.pointer = run.inWindow(
                CGPoint(x: card.frame.midX, y: card.frame.midY)
            )
            document.mouseMoved(
                with: try #require(
                    NSEvent.mouseEvent(
                        with: .mouseMoved,
                        location: pointed.pointer,
                        modifierFlags: [],
                        timestamp: ProcessInfo.processInfo.systemUptime,
                        windowNumber: pointed.windowNumber,
                        context: nil,
                        eventNumber: 0,
                        clickCount: 0,
                        pressure: 0
                    )
                )
            )
            try await run.settled("the card to show its options button") {
                tile.optionsButton?.superview === tile
            }
            let button = try #require(tile.optionsButton)
            let shown = MotionRecorder.fromTop(
                button.convert(button.bounds, to: nil),
                in: run.window
            )

            // The menu takes the Mac's key focus for its life.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .openCardOptionsMenu,
                    settling: "the card's menu to open",
                    until: { OpenMenu.lines() != nil }
                ) {
                    try run.click(
                        at: CGPoint(x: shown.midX, y: shown.midY)
                    )
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try OpenMenu.press("Play")
                try await run.settled("core to play the album") {
                    !run.calls("playReleases").isEmpty
                }
            }

            #expect(run.calls("playReleases") == ["\([page.release.id])"])
        }
    }

    private static func firstTrack(
        of page: FakeAlbumPage
    ) throws -> BridgeListedTrack {
        let first = try #require(
            page.page.trackList.trackGroups.first?.tracks.first
        )
        return page.listedTrack(first)
    }

    /// The fixture library over a core that answers a play of `page`'s
    /// release by playing `track`.
    private static func playing(
        _ track: BridgeListedTrack,
        of page: FakeAlbumPage
    ) throws -> FakeAppHandle {
        try GridLibraryFixture.handle(
            albums: GridLibraryFixture.albums,
            orderedReleaseIds: [page.release.id],
            playAnswer: .fakePlaying(
                .init(
                    track: .init(
                        trackId: track.trackId,
                        durationMs: track.durationMs
                    ),
                    display: .library(track: track)
                )
            )
        )
    }

    /// Chooses `line` on the third card's menu and checks the command and
    /// the queue button's badge.
    private func queueTheThirdAlbum(
        _ line: String,
        as interaction: Interaction
    ) async throws {
        let page = GridLibraryFixture.albums[2]
        let ids = page.page.trackList.trackGroups.flatMap(\.tracks).map(\.id)
        let command =
            interaction == .addAlbumNextFromCardMenu ? "addNext" : "addToQueue"
        try await GridWindow.openFake(
            .landscape,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                albumTrackIds: ids
            )
        ) { run in
            // The case reads the accessibility tree only after the count: a
            // read before it can leave SwiftUI a layout of the whole window
            // that lands inside the count.
            let over = try await run.overBudget(
                interaction,
                settling: "the album to be queued",
                until: { !run.calls(command).isEmpty }
            ) {
                try run.chooseFromCardMenu(line, of: page.album.title)
            }

            // The count stays on the queue button for longer than the app
            // takes to settle.
            #expect(try run.lists("8"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            let choices: [BridgeTrackChoice] = [
                .albums(albumIds: [page.album.id])
            ]
            #expect(
                run.calls("trackIdsOfChoices") == [
                    "\(choices), \(GridLibraryFixture.newestFirst), false"
                ]
            )
            #expect(run.calls(command) == ["\(ids)"])
        }
    }
}
