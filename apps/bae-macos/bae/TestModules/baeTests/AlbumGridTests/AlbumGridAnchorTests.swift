import BaeKit
import BaeKitServices
import MacServices
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// The slot the grid keeps on top, by the names at the places of the rows
/// core lays out, and the offsets it scrolls to for them.
@MainActor
@Suite("AlbumGridViewport anchor")
struct AlbumGridAnchorTests {
    /// The list whose rows the cases lay out.
    private let list = NSObject()

    private let metrics = bridgeAlbumGridColumns(width: 1000, fullWidth: false)
    private var columns: Int { Int(metrics.columns) }
    private var pitch: CGFloat { metrics.cardWidth + 60 + ThemeSpace.page }

    /// An area that shows 700 points of the rows, under no heading.
    private let area = BridgeAlbumGridArea(
        height: 700,
        openHeading: 0,
        collapsedHeading: 0,
        collapseTrack: HeaderCollapse.trackDistance,
        scale: 2
    )

    @Test("the person's scroll makes the card on top the anchor, by its album")
    func scrollSetsAnchor() {
        let viewport = viewport(offset: pitch * 3 + 10)
        #expect(viewport.anchor?.shows == album(at: 3 * columns))
        #expect(viewport.anchor?.delta == 10)
    }

    @Test("the detail on top is the anchor, by its album")
    func detailAnchor() {
        let open = 2 * columns
        let detailTop = 2 * pitch + metrics.cardWidth + 60 + ThemeSpace.edge
        let viewport = viewport(open: open, offset: detailTop + 20)
        #expect(viewport.anchor?.shows == .detail(albumId: "a\(open)"))
        #expect(viewport.anchor?.delta == 20)
    }

    @Test("a click anchors the card clicked where it stands on screen")
    func clickAnchorsCard() {
        let viewport = viewport(offset: pitch * 3 + 10)
        viewport.anchorCard(
            albumId: "a\(5 * columns)",
            position: 5 * columns,
            sectionId: nil
        )
        #expect(viewport.anchor?.slot == .position(5 * columns))
        // Two rows below the top, and 10 points past the top of the third.
        #expect(viewport.anchor?.delta == 10 - 2 * pitch)
        #expect(
            viewport.offset(
                of: .position(5 * columns),
                delta: viewport.anchor?.delta ?? 0
            ) == pitch * 3 + 10
        )
    }

    @Test(
        "the place of another card than the anchored one moves nothing",
        arguments: [
            // Another album's card.
            (false, String?.none),
            // The anchored album's card in an artist's group.
            (true, "artist"),
        ]
    )
    func anotherCardsPlaceMovesNothing(
        ofAnchoredAlbum: Bool,
        sectionId: String?
    ) {
        let viewport = viewport(offset: pitch * 3 + 10)
        let other = BridgeAlbumCard(
            albumId: ofAnchoredAlbum ? "a\(3 * columns)" : "other",
            sectionId: sectionId
        )
        #expect(viewport.anchor?.shows == album(at: 3 * columns))
        lay(
            viewport,
            albumPlace: (
                other,
                BridgeAlbumPlace(position: 0, sectionId: other.sectionId)
            )
        )
        #expect(viewport.anchor?.slot == .position(3 * columns))
    }

    @Test(
        "A position the window says the anchored card has left is no place for it",
        arguments: [
            (row: UInt64?(5), placed: true),
            (row: 7, placed: false),
            (row: nil, placed: false),
        ]
    )
    func aCardThatLeftItsPositionHasNoPlace(row: UInt64?, placed: Bool) {
        let shows = album(at: 5)
        let names = AlbumGridNames(
            list: ObjectIdentifier(list),
            model: AlbumGridModel(
                totalCount: 20,
                grouping: .flat(everyCardShowsArtistLine: true),
                metrics: metrics
            ),
            loadedCard: { BridgeAlbumCard(albumId: "a\($0)", sectionId: nil) },
            detail: nil,
            anchorMark: shows.card.map {
                AlbumGridAnchorMark(
                    card: $0,
                    window: BridgeAlbumGridWindowMark(
                        start: 0,
                        rowCount: 20,
                        row: row
                    )
                )
            }
        )
        #expect((names.coreSlot(keeping: shows) != nil) == placed)
    }

    @Test("the anchored card moves to the position core gives it")
    func anchoredAlbumFollowsItsPlace() {
        let viewport = viewport(offset: pitch * 3 + 10)
        let card = BridgeAlbumCard(albumId: "a\(3 * columns)", sectionId: nil)
        #expect(viewport.anchor?.shows == album(at: 3 * columns))
        lay(
            viewport,
            albumPlace: (
                card,
                BridgeAlbumPlace(
                    position: UInt64(4 * columns),
                    sectionId: nil
                )
            )
        )
        #expect(viewport.anchor?.slot == .position(4 * columns))
        #expect(viewport.anchor?.delta == 10)
    }

    @Test("scrolled back to its top, the grid keeps no slot on top")
    func theTopKeepsNoSlot() {
        let viewport = viewport(offset: pitch * 3 + 10)
        viewport.scrolled(to: 0)
        #expect(viewport.anchor == nil)
        #expect(viewport.held == nil)
    }

    @Test("at the top, the grid follows no card to another place")
    func theTopFollowsNoCard() {
        let viewport = viewport()
        viewport.anchorCard(albumId: "a1", position: 1, sectionId: nil)
        let card = BridgeAlbumCard(albumId: "a1", sectionId: nil)
        lay(
            viewport,
            albumPlace: (
                card,
                BridgeAlbumPlace(
                    position: UInt64(4 * columns),
                    sectionId: nil
                )
            )
        )
        #expect(viewport.anchor == nil)
    }

    @Test("at the top, a group added above the card keeps no slot on top")
    func theTopFollowsNoCardPastANewGroup() {
        let position = 2 * columns
        let after = section("b", at: position, count: 18 * columns)
        let viewport = viewport(
            grouping: .byArtist([section("a", at: 0, count: position), after])
        )
        viewport.anchorCard(
            albumId: "a\(position)",
            position: position,
            sectionId: "b"
        )
        lay(
            viewport,
            grouping: .byArtist([
                section("a", at: 0, count: columns),
                section("c", at: columns, count: columns),
                after,
            ]),
            albumPlace: (
                BridgeAlbumCard(albumId: "a\(position)", sectionId: "b"),
                BridgeAlbumPlace(position: UInt64(position), sectionId: "b")
            )
        )
        #expect(viewport.anchor == nil)
    }

    @Test(
        "A change of the artists' groups keeps the card that a reveal's pending scroll goes to"
    )
    func aPendingRevealKeepsItsCard() throws {
        let position = 2 * columns
        let after = section("b", at: position, count: 18 * columns)
        let viewport = viewport(
            grouping: .byArtist([section("a", at: 0, count: position), after])
        )
        let card = AlbumGridViewport.RevealedCard(
            albumId: "a\(position)",
            position: position,
            sectionId: "b"
        )
        let reveal = try #require(viewport.revealOffset(of: card))
        _ = viewport.revealScrolls(
            to: card,
            at: reveal.offset,
            stopsShort: reveal.stopsShort
        )
        viewport.anchor(
            .album(
                albumId: card.albumId,
                position: position,
                sectionId: "b"
            )
        )
        lay(
            viewport,
            grouping: .byArtist([
                section("a", at: 0, count: columns),
                section("c", at: columns, count: columns),
                after,
            ]),
            albumPlace: (
                BridgeAlbumCard(albumId: card.albumId, sectionId: "b"),
                BridgeAlbumPlace(position: UInt64(position), sectionId: "b")
            )
        )
        #expect(
            viewport.anchor?.slot == .position(position, sectionId: "b")
        )
    }

    @Test("a scroll to a track row at the top keeps no detail on top")
    func aRowScrollToTheTopKeepsNoDetail() {
        let viewport = viewport(open: 1, offset: pitch * 2)
        viewport.scrollsToRow(at: 0, inDetailOf: "a1")
        #expect(viewport.anchor == nil)
    }

    @Test("a new list ends the anchor")
    func releaseEndsAnchor() {
        let viewport = viewport()
        viewport.anchor(album(at: 5))
        viewport.release()
        #expect(viewport.anchor == nil)
    }

    @Test(
        "a reveal's offset puts its card on top, or stops short of it at the content's end until its detail opens"
    )
    func revealOffsetStopsShortAtTheEnd() throws {
        func card(_ position: Int) -> AlbumGridViewport.RevealedCard {
            .init(albumId: "a\(position)", position: position, sectionId: nil)
        }
        let last = 19 * columns
        let viewport = viewport()
        let near = try #require(viewport.revealOffset(of: card(2 * columns)))
        #expect(near.offset == 2 * pitch)
        #expect(!near.stopsShort)
        let far = try #require(viewport.revealOffset(of: card(last)))
        #expect(far.offset < 19 * pitch)
        #expect(far.stopsShort)

        lay(viewport, open: last, detail: 1000)
        let open = try #require(viewport.revealOffset(of: card(last)))
        #expect(open.offset == 19 * pitch)
        #expect(!open.stopsShort)
    }
}

/// The viewports, rows and sections that the anchor tests lay out.
extension AlbumGridAnchorTests {
    /// A viewport over `rowCount` rows of cards, laid out in `area`,
    /// showing 700 points scrolled to `offset`.
    private func viewport(
        rowCount: Int = 20,
        open: Int? = nil,
        offset: CGFloat = 0,
        grouping: AlbumGridGrouping = .flat(everyCardShowsArtistLine: true)
    ) -> AlbumGridViewport {
        let viewport = AlbumGridViewport()
        viewport.visibleHeight = 700
        viewport.area = area
        viewport.heights = AlbumGridRowHeights(
            cardText: 60,
            cardTextWithoutArtists: 44
        )
        viewport.heights.heading = 40
        lay(viewport, rowCount: rowCount, open: open, grouping: grouping)
        viewport.scrolled(to: offset)
        return viewport
    }

    /// Lays `rowCount` rows of cards, the card at each position of album
    /// "a`position`" and of the artist whose group has it, with the open
    /// album's detail `detail` points high.
    private func lay(
        _ viewport: AlbumGridViewport,
        rowCount: Int = 20,
        open: Int? = nil,
        detail: CGFloat = 400,
        grouping: AlbumGridGrouping = .flat(everyCardShowsArtistLine: true),
        albumPlace: (card: BridgeAlbumCard, place: BridgeAlbumPlace)? = nil
    ) {
        if let open {
            viewport.heights.details = ["a\(open)": detail]
        }
        let sections: [BridgeLibraryBrowseSection] =
            if case .byArtist(let sections) = grouping { sections }
            else { [] }
        viewport.lay(
            AlbumGridNames(
                list: ObjectIdentifier(list),
                model: AlbumGridModel(
                    totalCount: rowCount * columns,
                    grouping: grouping,
                    metrics: metrics
                ),
                loadedCard: { position in
                    BridgeAlbumCard(
                        albumId: "a\(position)",
                        sectionId: BridgeLibraryBrowseSection.containing(
                            UInt64(position),
                            in: sections
                        )?
                        .id
                    )
                },
                detail: open.map {
                    AlbumGridOpenCard(albumId: "a\($0)", position: $0)
                }
            ),
            at: metrics,
            albumPlace: albumPlace,
            stoppedPlace: nil,
            before: nil
        )
    }

    /// The card of the album the test rows show at `position`.
    private func album(at position: Int) -> AlbumGridAnchorSlot {
        .album(albumId: "a\(position)", position: position, sectionId: nil)
    }

    /// An artist's section of `count` cards from `position`.
    private func section(_ id: String, at position: Int, count: Int)
        -> BridgeLibraryBrowseSection
    {
        BridgeLibraryBrowseSection.fixture(
            id,
            title: id,
            firstPosition: UInt64(position),
            albumCount: UInt64(count),
            artistLines: Array(repeating: false, count: count)
        )
    }
}
