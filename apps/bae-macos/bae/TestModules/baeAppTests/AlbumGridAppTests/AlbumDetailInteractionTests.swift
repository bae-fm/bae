import CoreGraphics
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person opens an album of the next row while a detail is open, in a
/// window of the running app.
///
/// Spec, §2.1, *How the album grid moves*: opening another album while a
/// detail is open closes the old detail and opens the new one under the
/// clicked card.
@MainActor
@Suite("Switching an album's detail to another row")
struct AlbumDetailInteractionTests {
    @Test("An album of the next row moves the detail under its row")
    func anAlbumOfTheNextRowMovesTheDetail() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let recording = run.recording
            let rows = recording.cardRows()
            try #require(rows.count >= 2, "\(rows.count) rows of cards")
            let first = rows[0][0].title
            let sameRow = rows[0][rows[0].count - 1].title
            let nextRow = rows[1][0].title
            // How far one row of cards is below the one above it.
            let rowPitch = rows[1][0].frame.minY - rows[0][0].frame.minY
            _ = try await run.click(card: first, then: .open)
            // The next row is under the detail; scroll it into view.
            let open = try #require(recording.passes().last)
            let nextCard = try run.slot(of: nextRow, in: open)
            try await run.scroll(
                by: nextCard.minY - open.visible.minY - rowPitch
            )
            try await run.settled("the card \(nextRow) to be in view") {
                recording.card(nextRow) != nil
            }
            let id = try run.albumId(of: nextRow)

            let over = try await run.overBudget(
                .switchAlbumDetailToAnotherRow,
                settling: "the detail to show \(nextRow)",
                until: { run.showsDetail(of: id) }
            ) {
                try await run.click(card: nextRow)
            }

            let moved = try #require(recording.passes().last)
            // The detail left the first row, so the next row sits right
            // under it again, and the detail is under the next row.
            let sameRowCard = try run.slot(of: sameRow, in: moved)
            let nextRowCard = try run.slot(of: nextRow, in: moved)
            let nextDetail = try #require(moved.detail)
            #expect(abs(nextRowCard.minY - sameRowCard.minY - rowPitch) <= 1)
            #expect(nextDetail.minY > nextRowCard.maxY)
            #expect(run.calls("albumHead.setId").last == id)
            #expect(try run.lists("\(nextRow) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
