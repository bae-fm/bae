import CoreGraphics
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person closes an album's detail and opens another album while a detail
/// is open, in a window of the running app.
///
/// Spec, §2.1, *How the album grid moves*: every way of closing a detail runs
/// on the same spring, and opening another album while a detail is open
/// closes the old detail and opens the new one under the clicked card.
@MainActor
@Suite("Closing and switching an album's detail")
struct AlbumDetailInteractionTests {
    @Test("The close button closes the detail")
    func closeButtonClosesTheDetail() async throws {
        try await GridWindow.openFake(.landscape, hosting: .albumGrid) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)
            let close = try run.middle(of: "Close")

            let over = try await run.overBudget(
                .closeAlbumDetailByButton,
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try run.click(at: close)
            }

            #expect(try !run.lists("\(title) Track 1"))
            #expect(run.recording.card(title) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on the open album's card closes its detail")
    func openCardClosesItsDetail() async throws {
        try await GridWindow.openFake(.landscape, hosting: .albumGrid) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)

            let over = try await run.overBudget(
                .closeAlbumDetailByCard,
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try await run.click(card: title)
            }

            #expect(try !run.lists("\(title) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Another album of the row opens in the detail where it is")
    func anotherAlbumOfTheRowOpensInPlace() async throws {
        try await GridWindow.openFake(.landscape, hosting: .albumGrid) { run in
            let recording = run.recording
            let row = try #require(recording.cardRows().first)
            try #require(row.count >= 2, "\(row.count) cards in a row")
            let first = row[0].title
            let other = row[row.count - 1].title
            _ = try await run.click(card: first, then: .open)
            let opened = try #require(recording.passes().last)
            let firstCard = try run.slot(of: first, in: opened)
            let detail = try #require(opened.detail)
            let id = try run.albumId(of: other)

            let over = try await run.overBudget(
                .switchAlbumDetailInRow,
                settling: "the detail to show \(other)",
                until: { run.showsDetail(of: id) }
            ) {
                try await run.click(card: other)
            }

            let switched = try #require(recording.passes().last)
            let switchedDetail = try #require(switched.detail)
            #expect(abs(switchedDetail.minY - detail.minY) <= 1)
            #expect(
                abs(try run.slot(of: first, in: switched).minY - firstCard.minY)
                    <= 1
            )
            #expect(run.calls("albumHead.setId").last == id)
            #expect(try run.lists("\(other) Track 1"))
            #expect(try !run.lists("\(first) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("An album of the next row moves the detail under its row")
    func anAlbumOfTheNextRowMovesTheDetail() async throws {
        try await GridWindow.openFake(.landscape, hosting: .albumGrid) { run in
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

extension GridWindow {
    /// The frame the pass gives the card of the album titled `title`.
    func slot(of title: String, in pass: MotionRecording.Pass) throws
        -> CGRect
    {
        let key = try #require(
            recording.key(of: title, in: pass),
            "the pass has no slot for \(title)"
        )
        return try #require(pass.slots[key])
    }
}
