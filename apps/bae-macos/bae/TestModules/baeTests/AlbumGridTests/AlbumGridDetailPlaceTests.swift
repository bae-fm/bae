import BaeKit
import BaeKitServices
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// Where the album grid puts a card's detail, from the list's marks, the
/// window's span and core's place for the card.
@Suite("The place of an album's detail")
struct AlbumGridDetailPlaceTests {
    private static let card = BridgeAlbumCard(albumId: "open", sectionId: nil)

    /// A window of ten rows from position 20, which marks `row` as the card,
    /// or names no card with `names` false.
    private static func window(names: Bool = true, row: UInt64? = nil)
        -> ListViewDelivery<BridgeAlbumAppearance>
    {
        let rows = (20..<30)
            .map {
                BridgeAlbumAppearance(
                    album: makeBridgeAlbum(
                        id: "album-\($0)",
                        title: "Album \($0)",
                        artistNames: "Artist Name",
                        primaryReleaseId: "release-\($0)"
                    ),
                    primaryReleaseUnplayable: false,
                    displayArtistLine: nil
                )
            }
        return ListViewDelivery(
            start: 20,
            rows: rows,
            detailRows: names
                ? [BridgeAlbumDetailRow(card: card, row: row)] : []
        )
    }

    private static func place(_ position: UInt64) -> BridgeAlbumPlace {
        BridgeAlbumPlace(position: position, sectionId: nil)
    }

    private func found(
        window: ListViewDelivery<BridgeAlbumAppearance>,
        place: BridgeAlbumPlace??,
        placeFailed: Bool = false,
        underDrawnDetail: Bool = false,
        anotherOrder: Bool = false,
        listFailed: Bool = false,
        positions: Int = 100
    ) -> AlbumGridDetailPlace {
        AlbumGridDetailPlace(
            of: Self.card,
            window: window,
            place: place,
            placeFailed: placeFailed,
            underDrawnDetail: underDrawnDetail,
            anotherOrder: anotherOrder,
            listFailed: listFailed,
            positions: positions
        )
    }

    @Test("A failed read of the place draws no detail")
    func failedPlaceRead() {
        let place = found(
            window: Self.window(row: 3),
            place: nil,
            placeFailed: true
        )
        #expect(place == .unplaced)
    }

    @Test("A marked row wins over a place that names another position")
    func markedRow() {
        let place = found(
            window: Self.window(row: 3),
            place: .some(Self.place(50))
        )
        #expect(place == .at(23))
    }

    @Test("A window that doesn't name the drawn card yet keeps the frame")
    func unnamedDrawnCard() {
        let place = found(
            window: Self.window(names: false),
            place: .some(Self.place(50)),
            underDrawnDetail: true
        )
        #expect(place == .wait)
    }

    @Test("A window of another order that doesn't name the card yet waits")
    func unnamedCardInAnotherOrder() {
        let place = found(
            window: Self.window(names: false),
            place: .some(Self.place(50)),
            anotherOrder: true
        )
        #expect(place == .wait)
    }

    @Test("A window that doesn't name a new card yet draws no detail")
    func unnamedNewCard() {
        let place = found(
            window: Self.window(names: false),
            place: .some(Self.place(50))
        )
        #expect(place == .unplaced)
    }

    @Test("An unmarked card with no place yet draws no detail")
    func unansweredPlace() {
        let place = found(window: Self.window(), place: nil)
        #expect(place == .unplaced)
    }

    @Test("An unmarked card with no place yet in another order waits")
    func unansweredPlaceInAnotherOrder() {
        let place = found(
            window: Self.window(),
            place: nil,
            anotherOrder: true
        )
        #expect(place == .wait)
    }

    @Test("An album that left the list draws no detail")
    func goneAlbum() {
        let place = found(window: Self.window(), place: .some(nil))
        #expect(place == .unplaced)
    }

    @Test("An album that left the list is not waited for before it is marked")
    func goneAlbumTheWindowDoesNotName() {
        let place = found(
            window: Self.window(names: false),
            place: .some(nil),
            underDrawnDetail: true
        )
        #expect(place == .unplaced)
    }

    @Test("A place inside the window with no marked row waits")
    func placeInsideTheSpan() {
        let place = found(
            window: Self.window(),
            place: .some(Self.place(29))
        )
        #expect(place == .wait)
    }

    @Test("A place past the window's rows takes the detail")
    func placeOutsideTheSpan() {
        let place = found(
            window: Self.window(),
            place: .some(Self.place(30))
        )
        #expect(place == .at(30))
    }

    @Test("A position the rows about to be drawn lack waits")
    func positionPastTheRows() {
        let place = found(
            window: Self.window(row: 3),
            place: nil,
            positions: 23
        )
        #expect(place == .wait)
    }

    @Test("A failed read of the list draws no detail instead of waiting")
    func failedListRead() {
        let place = found(
            window: Self.window(),
            place: .some(Self.place(25)),
            listFailed: true
        )
        #expect(place == .unplaced)
    }
}
