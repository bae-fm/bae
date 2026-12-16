import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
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
        let first = try #require(
            page.page.trackList.trackGroups.first?.tracks.first
        )
        let track = BridgeListedTrack(
            trackId: first.id,
            display: .init(
                title: first.title,
                artistLine: page.album.artistLine,
                albumId: page.album.id,
                releaseId: page.release.id,
                albumTitle: page.album.title,
                coverImage: page.album.cover
            ),
            durationClock: first.durationClock,
            durationMs: 180_000,
            rating: first.rating
        )
        try await GridWindow.openFake(
            .landscape,
            handle: GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                orderedReleaseIds: [page.release.id],
                playAnswer: .fakePlaying(
                    .init(
                        track: .init(
                            trackId: track.trackId,
                            durationMs: 180_000
                        ),
                        display: .library(track: track)
                    )
                )
            )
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
            handle: GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                albumTrackIds: ids
            )
        ) { run in
            #expect(try !run.lists("8"))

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
