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

    /// A window of ten rows from position 20.
    private static func window() -> ListViewDelivery<BridgeAlbumAppearance> {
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
        return ListViewDelivery(start: 20, rows: rows)
    }

    /// The window's mark of the card, with no row unless `row` gives one.
    private static func mark(row: UInt64? = nil) -> BridgeAlbumDetailRow {
        BridgeAlbumDetailRow(card: card, row: row)
    }

    private static func place(_ position: UInt64) -> BridgeAlbumPlace {
        BridgeAlbumPlace(position: position, sectionId: nil)
    }

    private func found(
        marked: BridgeAlbumDetailRow?,
        place: BridgeAlbumPlace??,
        placeFailed: Bool = false,
        underDrawnDetail: Bool = false,
        anotherOrder: Bool = false,
        listFailed: Bool = false,
        grouping: AlbumGridGrouping = .flat(everyCardShowsArtistLine: false),
        totalCount: Int = 100
    ) -> AlbumGridDetailPlace {
        AlbumGridDetailPlace(
            marked: marked,
            window: Self.window(),
            place: place,
            placeFailed: placeFailed,
            underDrawnDetail: underDrawnDetail,
            anotherOrder: anotherOrder,
            listFailed: listFailed,
            grouping: grouping,
            totalCount: totalCount
        )
    }

    @Test("A failed read of the place draws no detail")
    func failedPlaceRead() {
        let place = found(
            marked: Self.mark(row: 3),
            place: nil,
            placeFailed: true
        )
        #expect(place == .unplaced)
    }

    @Test("A marked row wins over a place that names another position")
    func markedRow() {
        let place = found(
            marked: Self.mark(row: 3),
            place: .some(Self.place(50))
        )
        #expect(place == .at(23, sectionId: nil))
    }

    @Test("A window that doesn't name the drawn card yet keeps the frame")
    func unnamedDrawnCard() {
        let place = found(
            marked: nil,
            place: .some(Self.place(50)),
            underDrawnDetail: true
        )
        #expect(place == .wait)
    }

    @Test("A window of another order that doesn't name the card yet waits")
    func unnamedCardInAnotherOrder() {
        let place = found(
            marked: nil,
            place: .some(Self.place(50)),
            anotherOrder: true
        )
        #expect(place == .wait)
    }

    @Test("A window that doesn't name a new card yet draws no detail")
    func unnamedNewCard() {
        let place = found(
            marked: nil,
            place: .some(Self.place(50))
        )
        #expect(place == .unplaced)
    }

    @Test("An unmarked card with no place yet draws no detail")
    func unansweredPlace() {
        let place = found(marked: Self.mark(), place: nil)
        #expect(place == .unplaced)
    }

    @Test("An unmarked card with no place yet in another order waits")
    func unansweredPlaceInAnotherOrder() {
        let place = found(
            marked: Self.mark(),
            place: nil,
            anotherOrder: true
        )
        #expect(place == .wait)
    }

    @Test("An album that left the list draws no detail")
    func goneAlbum() {
        let place = found(marked: Self.mark(), place: .some(nil))
        #expect(place == .unplaced)
    }

    @Test("An album that left the list is not waited for before it is marked")
    func goneAlbumTheWindowDoesNotName() {
        let place = found(
            marked: nil,
            place: .some(nil),
            underDrawnDetail: true
        )
        #expect(place == .unplaced)
    }

    @Test("A place inside the window with no marked row waits")
    func placeInsideTheSpan() {
        let place = found(
            marked: Self.mark(),
            place: .some(Self.place(29))
        )
        #expect(place == .wait)
    }

    @Test("A place past the window's rows takes the detail")
    func placeOutsideTheSpan() {
        let place = found(
            marked: Self.mark(),
            place: .some(Self.place(30))
        )
        #expect(place == .at(30, sectionId: nil))
    }

    @Test("A position the rows about to be drawn lack waits")
    func positionPastTheRows() {
        let place = found(
            marked: Self.mark(row: 3),
            place: nil,
            totalCount: 23
        )
        #expect(place == .wait)
    }

    @Test("A grouped grid puts the card in the group its position is in")
    func groupedPosition() {
        let place = found(
            marked: Self.mark(row: 3),
            place: nil,
            grouping: .byArtist([
                BridgeLibraryBrowseSection.fixture(
                    "first",
                    title: "Artist Name",
                    firstPosition: 0,
                    albumCount: 23
                ),
                BridgeLibraryBrowseSection.fixture(
                    "second",
                    title: "Artist Name",
                    firstPosition: 23,
                    albumCount: 1
                ),
            ])
        )
        #expect(place == .at(23, sectionId: "second"))
    }

    @Test("A position the sections about to be drawn lack waits")
    func positionPastTheSections() {
        let place = found(
            marked: Self.mark(row: 3),
            place: nil,
            grouping: .byArtist([
                BridgeLibraryBrowseSection.fixture(
                    "first",
                    title: "Artist Name",
                    firstPosition: 0,
                    albumCount: 23
                )
            ])
        )
        #expect(place == .wait)
    }

    @Test("A failed read of the list draws no detail instead of waiting")
    func failedListRead() {
        let place = found(
            marked: Self.mark(),
            place: .some(Self.place(25)),
            listFailed: true
        )
        #expect(place == .unplaced)
    }
}
