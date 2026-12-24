import BaeKit
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// Where the album grid's rows lie, from their heights, and the offsets the
/// grid scrolls to from them.
@MainActor
@Suite("AlbumGridRows")
struct AlbumGridRowsTests {
    private let metrics = AlbumGridMetrics(width: 1000, fullWidth: false)
    private let cardText: CGFloat = 60
    private let cardTextWithoutArtists: CGFloat = 44
    private var columns: Int { metrics.columnCount }
    private var card: CGFloat { metrics.cardWidth + cardText }
    private var gap: CGFloat { AlbumGridMetrics.spacing }

    private func layout(
        count: Int,
        open: Int? = nil,
        sections: [BridgeLibraryBrowseSection] = [],
        idAt: @escaping (Int) -> String? = { "a\($0)" }
    ) -> AlbumGridLayout {
        AlbumGridLayout(
            totalCount: count,
            sections: sections,
            everyCardShowsArtistLine: true,
            columnCount: columns,
            idAt: idAt,
            open: open.map {
                AlbumGridOpenCard(albumId: "a\($0)", position: $0)
            }
        )
    }

    /// The rows of `layout`, with the detail of the card open at
    /// `detail.open` measured `detail.height` high.
    private func rows(
        _ layout: AlbumGridLayout,
        detail: (open: Int, height: CGFloat)? = nil,
        heading: CGFloat? = nil
    ) throws -> AlbumGridRows {
        try #require(
            AlbumGridRows(
                fit: AlbumGridFit(metrics: metrics) { _ in layout },
                heights: AlbumGridRowHeights(
                    cardText: cardText,
                    cardTextWithoutArtists: cardTextWithoutArtists,
                    heading: heading,
                    details: detail.map { ["a\($0.open)": $0.height] } ?? [:]
                )
            )
        )
    }

    @Test("card rows are a card's height and a gap apart")
    func cardRows() throws {
        let rows = try rows(layout(count: columns * 3 + 1))
        #expect(rows.rows.count == 4)
        for (index, row) in rows.rows.enumerated() {
            #expect(row.top == CGFloat(index) * (card + gap))
            #expect(row.height == card)
        }
        #expect(rows.height == 3 * (card + gap) + card)
    }

    @Test(
        "grouped by artist before the sections arrive, the grid lays out no flat rows"
    )
    func groupedBeforeSections() throws {
        let layout = AlbumGridLayout(
            shape: AlbumGridShape(
                totalCount: 10,
                grouping: .byArtist([]),
                columnCount: columns
            ),
            idAt: { "a\($0)" },
            opens: []
        )
        #expect(layout.isEmpty)
        let rows = try rows(layout)
        #expect(rows.rows.isEmpty)
        #expect(rows.height == 0)
    }

    @Test("no rows until a card is measured")
    func noRowsUnmeasured() {
        #expect(
            AlbumGridRows(
                fit: AlbumGridFit(metrics: metrics) { _ in layout(count: 10) },
                heights: AlbumGridRowHeights()
            ) == nil
        )
    }

    @Test("no rows until the open album's detail is measured")
    func noRowsBeforeTheDetailIsMeasured() {
        let layout = layout(count: columns * 2, open: 0)
        #expect(
            AlbumGridRows(
                fit: AlbumGridFit(metrics: metrics) { _ in layout },
                heights: AlbumGridRowHeights(
                    cardText: cardText,
                    cardTextWithoutArtists: cardTextWithoutArtists
                )
            ) == nil
        )
    }

    @Test(
        "the open album's detail stands an edge under its row, and the rows under it make room"
    )
    func openRowAndDetail() throws {
        let layout = layout(count: columns * 4, open: columns + 1)
        let rows = try rows(layout, detail: (columns + 1, 500))
        #expect(rows.rows[1].height == card)
        let detail = rows.rows[2]
        #expect(detail.top == rows.rows[1].top + card + ThemeSpace.edge)
        #expect(detail.height == 500)
        #expect(rows.rows[3].top == detail.top + 500 + gap)
        let detailIndex = try #require(
            layout.index(of: .detail(albumId: "a\(columns + 1)"))
        )
        #expect(rows.top(ofSlot: detailIndex) == detail.top)
    }

    @Test("an artist heading's row takes the measured heading's height")
    func headingRows() throws {
        let sections = [
            BridgeLibraryBrowseSection.fixture(
                "ar1",
                title: "Artist One",
                firstPosition: 0,
                albumCount: 2
            ),
            BridgeLibraryBrowseSection.fixture(
                "ar2",
                title: "Artist Two",
                firstPosition: 2,
                albumCount: 3
            ),
        ]
        let layout = layout(count: 5, sections: sections)
        #expect(
            AlbumGridRows(
                fit: AlbumGridFit(metrics: metrics) { _ in layout },
                heights: AlbumGridRowHeights(
                    cardText: cardText,
                    cardTextWithoutArtists: cardTextWithoutArtists
                )
            ) == nil,
            "no rows before the heading is measured"
        )
        let rows = try rows(layout, heading: 50)
        // Heading, one row of two cards, heading, one row of three.
        #expect(rows.rows.map(\.height) == [50, card, 50, card])
        let second = try #require(
            layout.index(of: .position(2, sectionId: "ar2"))
        )
        #expect(rows.top(ofSlot: second) == 50 + gap + card + gap + 50 + gap)
        #expect(layout.index(of: .position(2, sectionId: "ar1")) == nil)
    }

    @Test(
        "a row of cards with no artist line is shorter, and any card with one makes it taller"
    )
    func artistLineRows() throws {
        let rows = try rows(
            layout(count: columns * 2, sections: [lines]),
            heading: 50
        )
        let short = metrics.cardWidth + cardTextWithoutArtists
        #expect(rows.rows.map(\.height) == [50, short, card])
        #expect(rows.rows[2].top == 50 + gap + short + gap)
        #expect(
            rows.frame(ofSlot: columns, in: rows.rows[1], spansRow: false)
                .height == short
        )
    }

    /// An artist's group of two rows of cards, where core says only the
    /// second row's second card shows an artist line.
    private var lines: BridgeLibraryBrowseSection {
        var flags = Array(repeating: false, count: columns * 2)
        flags[columns + 1] = true
        return .fixture(
            "ar",
            title: "Artist",
            firstPosition: 0,
            albumCount: UInt64(columns * 2),
            artistLines: flags
        )
    }

    @Test(
        "a row of placeholders stands as tall as its cards will, by the positions that show an artist line"
    )
    func placeholderRows() throws {
        let unread = layout(count: columns * 2, sections: [lines]) { _ in nil }
        let shown = try rows(unread, heading: 50)
        let short = metrics.cardWidth + cardTextWithoutArtists
        #expect(shown.rows.map(\.height) == [50, short, card])
        let loaded = try rows(
            layout(count: columns * 2, sections: [lines]),
            heading: 50
        )
        #expect(Array(loaded.rows) == Array(shown.rows))
    }

    @Test("the row at an offset, the last past the end and the first above it")
    func rowAtOffset() throws {
        let rows = try rows(layout(count: columns * 3))
        #expect(rows.rowIndex(at: -10) == 0)
        #expect(rows.rowIndex(at: card + gap) == 1)
        #expect(rows.rowIndex(at: card + gap - 1) == 0)
        #expect(rows.rowIndex(at: 100_000) == 2)
        #expect(rows.rows(in: 0...(card + gap)).count == 2)
    }

    @Test(
        "a card's frame is its column's at a card's size, and a detail's is the whole row"
    )
    func slotFrames() throws {
        let rows = try rows(
            layout(count: columns * 2, open: 0),
            detail: (0, 300)
        )
        let first = rows.rows[0]
        #expect(
            rows.frame(ofSlot: 1, in: first, spansRow: false)
                == CGRect(
                    x: metrics.cardWidth + gap,
                    y: 0,
                    width: metrics.cardWidth,
                    height: card
                )
        )
        let detail = rows.rows[1]
        #expect(
            rows.frame(
                ofSlot: detail.slots.lowerBound,
                in: detail,
                spansRow: true
            )
            .width == metrics.rowWidth
        )
    }
}

/// The slot the grid keeps on top, and the offsets that keep it there.
@MainActor
@Suite("AlbumGridViewport anchor")
struct AlbumGridAnchorTests {
    private let metrics = AlbumGridMetrics(width: 1000, fullWidth: false)
    private var columns: Int { metrics.columnCount }
    private var pitch: CGFloat {
        metrics.cardWidth + 60 + AlbumGridMetrics.spacing
    }

    /// The rows of `rowCount` rows of cards, with the open album's detail
    /// `detail` points high.
    private func rows(
        rowCount: Int = 20,
        open: Int? = nil,
        detail: CGFloat = 400
    ) -> (AlbumGridRows, AlbumGridLayout) {
        let layout = AlbumGridLayout(
            totalCount: rowCount * columns,
            sections: [],
            everyCardShowsArtistLine: true,
            columnCount: columns,
            idAt: { "a\($0)" },
            open: open.map {
                AlbumGridOpenCard(albumId: "a\($0)", position: $0)
            }
        )
        let rows = AlbumGridRows(
            fit: AlbumGridFit(metrics: metrics) { _ in layout },
            heights: AlbumGridRowHeights(
                cardText: 60,
                cardTextWithoutArtists: 44,
                details: open.map { ["a\($0)": detail] } ?? [:]
            )
        )
        guard let rows else {
            preconditionFailure("The test's heights measure every row")
        }
        return (rows, layout)
    }

    /// An area that shows 700 points of the rows, under no heading.
    private let area = AlbumGridArea(
        height: 700 - albumGridRingReach,
        openHeading: 0,
        collapsedHeading: 0,
        scale: 2
    )

    /// A viewport over `rowCount` rows of cards, laid out in `area`,
    /// showing 700 points scrolled to `offset`.
    private func viewport(
        rowCount: Int = 20,
        open: Int? = nil,
        offset: CGFloat = 0
    ) -> AlbumGridViewport {
        let viewport = AlbumGridViewport()
        viewport.visibleHeight = 700
        viewport.area = area
        lay(viewport, rowCount: rowCount, open: open)
        viewport.scrolled(to: offset)
        return viewport
    }

    private func lay(
        _ viewport: AlbumGridViewport,
        rowCount: Int,
        open: Int?,
        detail: CGFloat = 400,
        albumPlace: (card: BridgeAlbumCard, place: BridgeAlbumPlace)? = nil
    ) {
        let (rows, layout) = rows(
            rowCount: rowCount,
            open: open,
            detail: detail
        )
        viewport.lay(rows, of: layout, albumPlace: albumPlace)
    }

    /// The card of the album the test layout shows at `position`.
    private func album(at position: Int) -> AlbumGridAnchorSlot {
        .album(albumId: "a\(position)", position: position, sectionId: nil)
    }

    @Test("the person's scroll makes the slot on top the anchor")
    func scrollSetsAnchor() {
        let viewport = AlbumGridViewport()
        viewport.visibleHeight = 700
        viewport.area = area
        lay(viewport, rowCount: 20, open: nil)
        #expect(viewport.anchor == nil)
        viewport.scrolled(to: albumGridRingReach + pitch * 3 + 10)
        #expect(viewport.anchor?.slot == .position(3 * columns))
        #expect(viewport.anchor?.delta == 10)
    }

    @Test("a row more than half scrolled past gives way to the row under it")
    func halfScrolledRowGivesWay() throws {
        let viewport = viewport()
        viewport.scrolled(to: albumGridRingReach + pitch * 3 + pitch * 0.6)
        #expect(viewport.anchor?.slot == .position(4 * columns))
        let delta = try #require(viewport.anchor?.delta)
        #expect(delta < 0)
    }

    @Test("the anchor's offset puts its slot on top, or the content's end")
    func anchorOffset() {
        let viewport = viewport()
        #expect(
            viewport.offset(of: .position(2 * columns))
                == albumGridRingReach + 2 * pitch
        )
        let end =
            albumGridRingReach + 20 * pitch - AlbumGridMetrics.spacing
            + AlbumGridRows.bottomPadding - 700
        let last = viewport.offset(of: .position(19 * columns)) ?? 0
        #expect(abs(last - end) < 0.01)
    }

    @Test("a new column count puts the anchor on top")
    func columnChangePutsOnTop() {
        let (rows, layout) = rows()
        let state = AlbumGridScrollState(
            anchor: AlbumGridAnchor(shows: album(at: 3 * columns), delta: 10),
            offset: 0
        )
        let next = AlbumGridPlace.step(
            state,
            .columnsChanged,
            rows: rows,
            layout: layout
        )
        #expect(next.anchor?.delta == 0)
        #expect(next.anchor?.shows == state.anchor?.shows)
    }

    @Test("the open album's detail can be the anchor")
    func detailAnchor() {
        let viewport = viewport(open: 2 * columns)
        let rowsAbove = albumGridRingReach + 2 * pitch
        let detailTop =
            rowsAbove + metrics.cardWidth + 60 + ThemeSpace.edge
        viewport.scrolled(to: detailTop + 20)
        #expect(viewport.anchor?.slot == .detail(albumId: "a\(2 * columns)"))
        #expect(viewport.anchor?.delta == 20)
    }

    @Test("the detail stays the anchor while any of it covers the top")
    func detailStaysOnTop() {
        let viewport = viewport(open: 2 * columns)
        let rowsAbove = albumGridRingReach + 2 * pitch
        let detailTop =
            rowsAbove + metrics.cardWidth + 60 + ThemeSpace.edge
        viewport.scrolled(to: detailTop + 300)
        #expect(viewport.anchor?.slot == .detail(albumId: "a\(2 * columns)"))
        #expect(viewport.anchor?.delta == 300)
    }

    @Test("the scroll in the gap under an open detail has the next row on top")
    func gapUnderDetailGivesTheNextRow() {
        let viewport = viewport(open: 2 * columns)
        let detailBottom =
            albumGridRingReach + 2 * pitch + metrics.cardWidth + 60
            + ThemeSpace.edge + 400
        viewport.scrolled(to: detailBottom + 16)
        #expect(viewport.anchor?.slot == .position(3 * columns))
        #expect(viewport.anchor?.delta == 16 - AlbumGridMetrics.spacing)
    }

    @Test("the open album's row is on top until half of its card is past")
    func openRowStaysUntilHalfItsCardIsPast() {
        let viewport = viewport(open: 2 * columns)
        let half = (metrics.cardWidth + 60) / 2
        viewport.scrolled(to: albumGridRingReach + 2 * pitch + half - 4)
        #expect(viewport.anchor?.slot == .position(2 * columns))
    }

    @Test("a click anchors the card clicked where it stands on screen")
    func clickAnchorsCard() {
        let viewport = viewport(offset: albumGridRingReach + pitch * 3 + 10)
        viewport.anchorCard(
            albumId: "a\(5 * columns)",
            position: 5 * columns,
            sectionId: nil
        )
        #expect(viewport.anchor?.slot == .position(5 * columns))
        // Two rows below the top, and 10 points past the top of the third.
        #expect(
            viewport.anchor?.delta == 10 - 2 * pitch
        )
        #expect(
            viewport.offset(
                of: .position(5 * columns),
                delta: viewport.anchor?.delta ?? 0
            ) == albumGridRingReach + pitch * 3 + 10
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
        let viewport = viewport()
        let other = BridgeAlbumCard(
            albumId: ofAnchoredAlbum ? "a\(3 * columns)" : "other",
            sectionId: sectionId
        )
        viewport.scrolled(to: albumGridRingReach + pitch * 3 + 10)
        #expect(viewport.anchor?.shows == album(at: 3 * columns))
        lay(
            viewport,
            rowCount: 20,
            open: nil,
            albumPlace: (
                other,
                BridgeAlbumPlace(position: 0, sectionId: other.sectionId)
            )
        )
        #expect(viewport.anchor?.slot == .position(3 * columns))
    }

    @Test("the anchored card moves to the position core gives it")
    func anchoredAlbumFollowsItsPlace() {
        let viewport = viewport()
        viewport.scrolled(to: albumGridRingReach + pitch * 3 + 10)
        let card = BridgeAlbumCard(albumId: "a\(3 * columns)", sectionId: nil)
        #expect(viewport.anchor?.shows == album(at: 3 * columns))
        lay(
            viewport,
            rowCount: 20,
            open: nil,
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

    @Test(
        "an album carried into a new list takes the first slot of its row once the rows hold it"
    )
    func carriedAlbumTakesRowStart() {
        let viewport = viewport()
        viewport.anchor(album(at: 3 * columns))
        viewport.carryAnchoredAlbum(
            BridgeAlbumCard(albumId: "a\(3 * columns)", sectionId: nil),
            to: 4 * columns + 2,
            sectionId: nil
        )
        lay(viewport, rowCount: 20, open: nil)
        #expect(viewport.anchor?.shows == album(at: 4 * columns))
        #expect(viewport.anchor?.shows.takesTopSlot == false)
        #expect(
            viewport.offset(of: .position(4 * columns))
                == albumGridRingReach + 4 * pitch
        )
    }

    @Test("a new list ends the anchor")
    func releaseEndsAnchor() {
        let viewport = viewport()
        viewport.anchor(album(at: 5))
        viewport.release()
        #expect(viewport.anchor == nil)
    }
}

/// The offset a reveal scrolls its album's card to.
extension AlbumGridAnchorTests {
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
        #expect(near.offset == albumGridRingReach + 2 * pitch)
        #expect(!near.stopsShort)
        let far = try #require(viewport.revealOffset(of: card(last)))
        #expect(far.offset < albumGridRingReach + 19 * pitch)
        #expect(far.stopsShort)

        lay(viewport, rowCount: 20, open: last, detail: 1000)
        let open = try #require(viewport.revealOffset(of: card(last)))
        #expect(open.offset == albumGridRingReach + 19 * pitch)
        #expect(!open.stopsShort)
    }
}

/// Where the slots stand on screen as the rows change: the slot kept stays
/// where it is whatever the rows hold above it.
extension AlbumGridAnchorTests {
    /// Where `slot` shows on screen: its top less the shift and the offset.
    private func screenY(
        of slot: AlbumGridSlot,
        in placed: (AlbumGridRows, AlbumGridLayout),
        shift: CGFloat,
        offset: CGFloat
    ) throws -> CGFloat {
        let index = try #require(placed.1.index(of: slot))
        let top = try #require(placed.0.top(ofSlot: index))
        return top + albumGridRingReach - shift - offset
    }

    @Test(
        "a detail that opens above the slot on top keeps that slot where it is on screen, with the scroll where it is"
    )
    func detailOpensAboveAnchor() throws {
        let offset = albumGridRingReach + pitch * 3 + 10
        let anchor = AlbumGridAnchor(shows: album(at: 3 * columns), delta: 10)
        let state = AlbumGridScrollState(anchor: anchor, offset: offset)
        let before = rows()
        // The album in the row above the top opens: its detail stands
        // between that row and the slot on top.
        let after = rows(open: 2 * columns)
        let placed = AlbumGridPlace.place(
            state,
            rows: after.0,
            layout: after.1,
            area: area
        )
        // The rows stand lifted by how far the anchor's place moved.
        let shift = placed.offset - offset
        #expect(shift > 0)
        let slot = anchor.slot
        #expect(
            try screenY(
                of: slot,
                in: after,
                shift: shift,
                offset: offset
            )
                == (try screenY(
                    of: slot,
                    in: before,
                    shift: 0,
                    offset: offset
                ))
        )
    }

    @Test("an event that names no new slot keeps the anchor where it is")
    func eventsKeepAnchorOnScreen() throws {
        let rows = rows()
        let state = AlbumGridScrollState(
            anchor: AlbumGridAnchor(shows: album(at: 3 * columns), delta: 10),
            offset: albumGridRingReach + pitch * 3 + 10
        )
        let moved = AlbumGridPlace.step(
            state,
            .albumMoved(
                card: BridgeAlbumCard(
                    albumId: "a\(3 * columns)",
                    sectionId: nil
                ),
                position: 4 * columns,
                sectionId: nil,
                takesTopSlot: false
            ),
            rows: rows.0,
            layout: rows.1
        )
        let placed = AlbumGridPlace.place(
            moved,
            rows: rows.0,
            layout: rows.1,
            area: area
        )
        #expect(placed.offset == albumGridRingReach + pitch * 4 + 10)
    }

    @Test("the partition point is the first index past the leading run")
    func partitionPointAtItsBoundaries() {
        let values = [0, 2, 2, 5]
        func first(atLeast value: Int) -> Int {
            values.indices.partitionPoint { values[$0] < value }
        }
        #expect(first(atLeast: -1) == 0)
        #expect(first(atLeast: 0) == 0)
        #expect(first(atLeast: 2) == 1)
        #expect(first(atLeast: 3) == 3)
        #expect(first(atLeast: 5) == 3)
        #expect(first(atLeast: 6) == 4)
        #expect((3..<3).partitionPoint { _ in true } == 3)
    }

    @Test("the built span covers the visible area with a margin")
    func builtSpanCoversVisibleArea() {
        for offset in stride(from: CGFloat(0), to: 3000, by: 37) {
            let span = AlbumGridPlace.builtSpan(
                offset: offset,
                visibleHeight: 700
            )
            let top = offset - albumGridRingReach
            #expect(span.lowerBound <= top - 700 * 0.75 + 0.01)
            #expect(span.upperBound >= top + 700 * 1.75 - 0.01)
        }
    }
}
