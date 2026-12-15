import BaeKit
import Testing

@testable import baeGridTestSupport
@testable import baeWorkBudgets
@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

/// The person plays or queues an album from its card's menu, in a window of
/// the running app over this bundle's library. Each test deletes its album
/// once it has checked, which takes the album's tracks out of the queue, so
/// that the next test starts with nothing queued.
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
        try await GridWindow.open(.landscape) { run in
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
            let id = try run.albumId(of: title)
            let store = run.target.playbackStore

            let over = try await run.overBudget(
                .playAlbumFromCardMenu,
                settling: "the album to play",
                until: { store.trackLine?.moving == true }
            ) {
                try run.chooseFromCardMenu("Play", of: title)
            }

            // The now playing bar names a track of the chosen album.
            let shown = try #require(store.nowPlaying.display?.library)
            #expect(shown.albumId == id)
            #expect(
                run.buttonNames()
                    .contains(
                        "Now playing, \(shown.title) by \(shown.artistLine.text)"
                    ),
                "the window's buttons: \(run.buttonNames())"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            try await run.target.library.albumWrites.deleteAlbum(id)
            try await run.settled("the album's tracks to leave the player") {
                store.trackLine == nil
            }
        }
    }

    /// Chooses `line` on the menu of the grid's third card, one of the newest
    /// albums, which no other test of this bundle reads by name, expects the
    /// queue button to show the album's 8 tracks added, and then deletes that
    /// album.
    private func queueTheThirdAlbum(
        _ line: String,
        as interaction: Interaction
    ) async throws {
        try await GridWindow.open(.landscape) { run in
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
            let id = try run.albumId(of: title)
            let store = run.target.playbackStore
            #expect(try !run.lists("8"))

            let over = try await run.overBudget(
                interaction,
                settling: "the album to be queued",
                until: { store.upNextCount == 8 }
            ) {
                try run.chooseFromCardMenu(line, of: title)
            }

            // The count stays on the queue button for longer than the app
            // takes to settle.
            #expect(try run.lists("8"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            try await run.target.library.albumWrites.deleteAlbum(id)
            try await run.settled("the album's tracks to leave the queue") {
                store.upNextCount == 0
            }
        }
    }
}
