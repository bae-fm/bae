import CoreGraphics
import Testing

@testable import bae

/// The album grid opens one album's detail at a time, under that album's
/// row. Opening another album of the same row shows it in the detail where
/// the detail is; opening one of another row moves the detail under that
/// row.
@MainActor
@Suite("Opening another album while a detail is open")
struct AlbumDetailSwapTests {
    @Test(
        "Another album opens in place in its row and in another row moves the detail"
    )
    func anotherAlbumOpensInPlaceInItsRowAndMovesTheDetailToAnother()
        async throws
    {
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            let recording = run.recording
            let rows = recording.cardRows()
            try #require(rows.count >= 2, "\(rows.count) rows of cards")
            try #require(rows[0].count >= 2, "\(rows[0].count) cards in a row")
            let first = rows[0][0].title
            let sameRow = rows[0][rows[0].count - 1].title
            let nextRow = rows[1][0].title
            // How far one row of cards is below the one above it.
            let rowPitch = rows[1][0].frame.minY - rows[0][0].frame.minY

            _ = try await run.click(
                card: first,
                expecting: UiTestEvent.detailOpened
            )
            let opened = try #require(recording.passes().last)
            let firstCard = try run.slot(of: first, in: opened)
            let detail = try #require(opened.detail)

            _ = try await run.click(
                card: sameRow,
                expecting: UiTestEvent.detailSwitched
            )
            // The detail shows the other album where it showed the first,
            // under the same row, which stays where it was.
            let switched = try #require(recording.passes().last)
            #expect(
                switched.openDetails.count == 1,
                "\(first) closes as \(sameRow) opens: \(switched.openDetails)"
            )
            let switchedDetail = try #require(switched.detail)
            #expect(abs(switchedDetail.minY - detail.minY) <= 1)
            #expect(
                abs(try run.slot(of: first, in: switched).minY - firstCard.minY)
                    <= 1
            )

            // The next row is under the detail; scroll it into view.
            let nextCard = try run.slot(of: nextRow, in: switched)
            try await run.scroll(
                by: nextCard.minY - switched.visible.minY - rowPitch
            )
            try await Wait.until("the card \(nextRow) to be in view") {
                recording.card(nextRow) != nil
            }
            _ = try await run.click(
                card: nextRow,
                expecting: UiTestEvent.detailSwitched
            )
            let moved = try #require(recording.passes().last)
            #expect(
                moved.openDetails.count == 1,
                "\(sameRow) closes as \(nextRow) opens: \(moved.openDetails)"
            )
            // The detail left the first row, so the next row sits right
            // under it again, and the detail is under the next row.
            let sameRowCard = try run.slot(of: sameRow, in: moved)
            let nextRowCard = try run.slot(of: nextRow, in: moved)
            let nextDetail = try #require(moved.detail)
            #expect(abs(nextRowCard.minY - sameRowCard.minY - rowPitch) <= 1)
            #expect(nextDetail.minY > nextRowCard.maxY)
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

extension MotionRecording.Pass {
    /// The detail slots that are open: taller than a sliver.
    var openDetails: [String] {
        slots.filter { $0.key.hasPrefix("detail") && $0.value.height > 2 }
            .keys.sorted()
    }
}
