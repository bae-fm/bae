import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person answers the question a card's *Delete album…* asks, in a window
/// over a fake library that answers with the changed grid.
///
/// Spec, §2.1: deleting an album asks first, and a delete that succeeds takes
/// the album from the library.
@MainActor
@Suite("Deleting an album from its card")
struct DeleteAlbumInteractionTests {
    @Test("Delete on the question takes the album from the grid")
    func deleteTakesTheAlbumFromTheGrid() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .delete
            )
        ) { run in
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
            let id = try run.albumId(of: title)
            // The question takes the Mac's key focus.
            try await run.withKeyFocus {
                try run.chooseFromCardMenu("Delete album…", of: title)
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let delete = try run.button("Delete", of: panel)

                let over = try await run.overBudget(
                    .deleteAlbum,
                    settling: "the album to leave the grid",
                    until: {
                        run.questionPanel == nil
                            && run.recording.card(title) == nil
                    }
                ) {
                    HostedInput.press(delete)
                }

                #expect(try !run.lists(title))
                #expect(run.calls("deleteAlbum") == [id])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
