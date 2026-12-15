import BaeKit
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person answers the question a card's *Delete album…* asks, in a window
/// of the running app over this bundle's library, which the delete changes.
///
/// Spec, §2.1: deleting an album asks first, and a delete that succeeds takes
/// the album from the library.
@MainActor
@Suite("Deleting an album from its card")
struct DeleteAlbumInteractionTests {
    @Test("Delete on the question takes the album from the grid")
    func deleteTakesTheAlbumFromTheGrid() async throws {
        try await GridWindow.open(.landscape) { run in
            // One of the newest albums, which no other test of this bundle
            // reads by name.
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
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
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
