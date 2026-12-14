import BaeKit
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

/// The person queues an album from its card's menu, in a window of
/// the running app over this bundle's library. Each test deletes its album
/// once it has checked, which takes the album's tracks out of the queue, so
/// that the next test starts with nothing queued.
///
/// Spec, §2.1: a grid card's menu offers Add next and Add to queue.
@MainActor
@Suite("Queueing from a card's menu")
struct CardMenuQueueInteractionTests {
    @Test("Add to queue on a card's menu queues the album")
    func addToQueueOnACardsMenu() async throws {
        try await withTheThirdAlbum { run, title in
            let store = run.target.playbackStore

            let over = try await run.overBudget(
                .addAlbumToQueueFromCardMenu,
                settling: "the album to be queued",
                until: { store.upNextCount == 8 }
            ) {
                try run.chooseFromCardMenu("Add to queue", of: title)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Add next on a card's menu queues the album next")
    func addNextOnACardsMenu() async throws {
        try await withTheThirdAlbum { run, title in
            let store = run.target.playbackStore

            let over = try await run.overBudget(
                .addAlbumNextFromCardMenu,
                settling: "the album to be queued",
                until: { store.upNextCount == 8 }
            ) {
                try run.chooseFromCardMenu("Add next", of: title)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Runs `body` in a window with the title of the grid's third card, one of
    /// the newest albums, which no other test of this bundle reads by name,
    /// and then deletes that album.
    private func withTheThirdAlbum(
        _ body: (GridWindow, String) async throws -> Void
    ) async throws {
        try await GridWindow.open(.landscape) { run in
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
            let id = try run.albumId(of: title)

            try await body(run, title)

            try await run.target.library.albumWrites.deleteAlbum(id)
            try await run.settled("the album's tracks to leave the queue") {
                run.target.playbackStore.upNextCount == 0
            }
        }
    }
}
