import BaeKit
import BaeKitStore
import Observation
import Testing

@testable import BaeKitServices

/// What an answer tells a view that read a card's mark before any answer
/// named the card, and that draws the card in the window's row 2.
@MainActor
@Suite("AlbumCardMarks")
struct AlbumCardMarksTests {
    private static let card = BridgeAlbumCard(albumId: "al-1", sectionId: nil)

    @Test(
        "An answer that names the card in the drawn row tells the view nothing"
    )
    func theDrawnRowTellsNothing() {
        #expect(!tells(row: 2))
    }

    @Test("An answer that names the card in another row tells the view")
    func anotherRowTells() {
        #expect(tells(row: 3))
    }

    @Test("An answer whose window lacks the card tells the view")
    func noRowTells() {
        #expect(tells(row: nil))
    }

    /// Whether an answer that names the card in `row` tells the view.
    private func tells(row: UInt64?) -> Bool {
        let marks = AlbumCardMarks()
        let told = Recorded(false)
        let first = withObservationTracking {
            marks.row(of: Self.card, drawnIn: 2)
        } onChange: {
            told.change { $0 = true }
        }
        #expect(first == nil)
        marks.ask([Self.card])
        let windowRow = row.map {
            BridgeAlbumWindowRow(index: $0, sectionId: nil)
        }
        marks.take([BridgeAlbumMarkedRow(card: Self.card, row: windowRow)])
        return told.value
    }
}
