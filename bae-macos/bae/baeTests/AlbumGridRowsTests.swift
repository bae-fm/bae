import BaeKit
import SwiftUI
import Testing

@testable import bae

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

    private func rows(
        _ layout: AlbumGridLayout,
        detail: CGFloat? = nil,
        heading: CGFloat? = nil
    ) throws -> AlbumGridRows {
        try #require(
            AlbumGridRows(
                layout: layout,
                metrics: metrics,
                heights: AlbumGridRowHeights(
                    cardText: cardText,
                    cardTextWithoutArtists: cardTextWithoutArtists,
                    heading: heading,
                    detail: detail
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

    @Test("no rows until a card is measured")
    func noRowsUnmeasured() {
        #expect(
            AlbumGridRows(
                layout: layout(count: 10),
                metrics: metrics,
                heights: AlbumGridRowHeights()
            ) == nil
        )
    }

    @Test(
        "the open album's row ends an edge above its detail, and the rows under it make room"
    )
    func openRowAndDetail() throws {
        let layout = layout(count: columns * 4, open: columns + 1)
        let rows = try rows(layout, detail: 500)
        #expect(rows.rows[1].height == card + ThemeSpace.edge - gap)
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
                layout: layout,
                metrics: metrics,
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
        #expect(loaded.rows == shown.rows)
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
        let rows = try rows(layout(count: columns * 2, open: 0), detail: 300)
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

    /// A viewport over `rowCount` rows of cards, laid out, showing 700
    /// points scrolled to `offset`.
    private func viewport(
        rowCount: Int = 20,
        open: Int? = nil,
        offset: CGFloat = 0
    ) throws -> AlbumGridViewport {
        let viewport = AlbumGridViewport()
        lay(viewport, rowCount: rowCount, open: open)
        viewport.setScroll(scroll(offset, rowCount: rowCount))
        return viewport
    }

    private func lay(_ viewport: AlbumGridViewport, rowCount: Int, open: Int?) {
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
        viewport.lay(
            AlbumGridRows(
                layout: layout,
                metrics: metrics,
                heights: AlbumGridRowHeights(
                    cardText: 60,
                    cardTextWithoutArtists: 44,
                    detail: 400
                )
            ),
            of: layout
        )
    }

    private func scroll(_ offset: CGFloat, rowCount: Int) -> AlbumGridScroll {
        let content = CGFloat(rowCount) * pitch + 100
        return AlbumGridScroll(
            offset: offset,
            visibleHeight: 700,
            offsets: 0...(content - 700)
        )
    }

    /// The card of the album the test layout shows at `position`.
    private func album(at position: Int) -> AlbumGridAnchorSlot {
        .album(albumId: "a\(position)", position: position, sectionId: nil)
    }

    @Test("the person's scroll makes the slot on top the anchor")
    func scrollSetsAnchor() throws {
        let viewport = try viewport()
        #expect(viewport.anchor == nil)
        viewport.setScroll(
            scroll(albumGridRingReach + pitch * 3 + 10, rowCount: 20)
        )
        #expect(viewport.anchor?.slot == .position(3 * columns))
        #expect(viewport.anchor?.delta == 10)
    }

    @Test("a row more than half scrolled past gives way to the row under it")
    func halfScrolledRowGivesWay() throws {
        let viewport = try viewport()
        viewport.setScroll(
            scroll(albumGridRingReach + pitch * 3 + pitch * 0.6, rowCount: 20)
        )
        #expect(viewport.anchor?.slot == .position(4 * columns))
        let delta = try #require(viewport.anchor?.delta)
        #expect(delta < 0)
    }

    @Test(
        "the grid's own scroll keeps the anchor, and a change of the rows puts it back"
    )
    func ownScrollKeepsAnchor() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 5))
        let target = try #require(viewport.offset(of: .position(5)))
        viewport.scrolls(to: target)
        viewport.setScroll(scroll(target, rowCount: 20))
        #expect(viewport.anchor?.slot == .position(5))

        // The rows above it grew, and the scroll view left the offset
        // where it was: the grid scrolls the anchor back where it was.
        viewport.anchor(album(at: 2 * columns))
        lay(viewport, rowCount: 20, open: 0)
        let moved = try #require(viewport.anchorOffset)
        #expect(viewport.setScroll(scroll(target, rowCount: 21)) == moved)
        #expect(viewport.anchor?.slot == .position(2 * columns))
    }

    @Test("a scroll the content's new end stops keeps the anchor")
    func clampedScrollKeepsAnchor() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 19 * columns))
        let end = scroll(0, rowCount: 18).offsets.upperBound
        viewport.setScroll(scroll(end, rowCount: 18))
        #expect(viewport.anchor?.slot == .position(19 * columns))
    }

    @Test(
        "a taller visible area that clamps the scroll at the content's end makes the slot on top the anchor"
    )
    func visibleAreaClampMovesAnchor() throws {
        let start = scroll(0, rowCount: 20).offsets.upperBound
        let viewport = try viewport()
        viewport.setScroll(scroll(start, rowCount: 20))
        let before = try #require(viewport.anchor)
        // The header above the grid collapses: the visible area grows by
        // 100 points, the end comes 100 points closer, and the scroll view
        // clamps the offset there.
        let end = start - 100
        let content = start + 700
        #expect(
            viewport.setScroll(
                AlbumGridScroll(
                    offset: start,
                    visibleHeight: content - end,
                    offsets: 0...end
                )
            ) == nil
        )
        viewport.setScroll(
            AlbumGridScroll(
                offset: end,
                visibleHeight: content - end,
                offsets: 0...end
            )
        )
        #expect(viewport.anchor == viewport.topSlot())
        #expect(viewport.anchor != before)
    }

    @Test(
        "the anchored album moves to the position core gives it, and another album's place moves nothing"
    )
    func anchoredAlbumFollowsItsPlace() throws {
        let viewport = try viewport()
        viewport.setScroll(
            scroll(albumGridRingReach + pitch * 3 + 10, rowCount: 20)
        )
        let albumId = "a\(3 * columns)"
        #expect(viewport.anchor?.shows == album(at: 3 * columns))
        viewport.moveAnchoredAlbum("other", to: 0, sectionId: nil)
        #expect(viewport.anchor?.slot == .position(3 * columns))
        viewport.moveAnchoredAlbum(albumId, to: 4 * columns, sectionId: nil)
        #expect(viewport.anchor?.slot == .position(4 * columns))
        #expect(viewport.anchor?.delta == 10)
    }

    @Test("a move while the scroll view scrolls is the person's")
    func personScrollMovesAnchor() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 5))
        viewport.scrolls(to: 900)
        _ = viewport.setPhase(.interacting)
        #expect(
            viewport.setScroll(
                scroll(albumGridRingReach + pitch * 6, rowCount: 20)
            ) == nil
        )
        #expect(viewport.anchor?.slot == .position(6 * columns))
    }

    @Test("a move with nothing asked is the person's, as a wheel's")
    func wheelScrollMovesAnchor() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 5))
        viewport.setScroll(scroll(albumGridRingReach + pitch * 6, rowCount: 20))
        #expect(viewport.anchor?.slot == .position(6 * columns))
    }

    @Test(
        "a move at rest while the grid's scroll is on its way keeps the anchor and scrolls to it"
    )
    func driftKeepsAnchor() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 5))
        let target = try #require(viewport.anchorOffset)
        viewport.scrolls(to: target)
        #expect(viewport.setScroll(scroll(target + 40, rowCount: 20)) == target)
        #expect(viewport.anchor?.slot == .position(5))
    }

    @Test("the anchor's offset puts its slot on top, or the content's end")
    func anchorOffset() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 2 * columns))
        #expect(viewport.anchorOffset == albumGridRingReach + 2 * pitch)

        viewport.anchor(album(at: 19 * columns))
        let end =
            albumGridRingReach + 20 * pitch - AlbumGridMetrics.spacing
            + AlbumGridRows.bottomPadding - 700
        #expect(abs((viewport.anchorOffset ?? 0) - end) < 0.01)
    }

    @Test("a new column count puts the anchor on top")
    func columnChangePutsOnTop() throws {
        let viewport = try viewport()
        viewport.setScroll(
            scroll(albumGridRingReach + pitch * 3 + 10, rowCount: 20)
        )
        viewport.putAnchorOnTop()
        #expect(viewport.anchorOffset == albumGridRingReach + 3 * pitch)
    }

    @Test("the open album's detail can be the anchor")
    func detailAnchor() throws {
        let viewport = try viewport(open: 2 * columns)
        let rowsAbove = albumGridRingReach + 2 * pitch
        let detailTop =
            rowsAbove + metrics.cardWidth + 60 + ThemeSpace.edge
        viewport.setScroll(scroll(detailTop + 20, rowCount: 20))
        #expect(viewport.anchor?.slot == .detail(albumId: "a\(2 * columns)"))
        #expect(viewport.anchor?.delta == 20)
    }

    @Test("the detail stays the anchor while any of it covers the top")
    func detailStaysOnTop() throws {
        let viewport = try viewport(open: 2 * columns)
        let rowsAbove = albumGridRingReach + 2 * pitch
        let detailTop =
            rowsAbove + metrics.cardWidth + 60 + ThemeSpace.edge
        viewport.setScroll(scroll(detailTop + 300, rowCount: 20))
        #expect(viewport.anchor?.slot == .detail(albumId: "a\(2 * columns)"))
        #expect(viewport.anchor?.delta == 300)
    }

    @Test(
        "an album carried into a new list takes the first slot of its row at the next keep"
    )
    func carriedAlbumTakesRowStart() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 3 * columns))
        viewport.carryAnchoredAlbum(
            "a\(4 * columns + 2)",
            to: 4 * columns + 2,
            sectionId: nil
        )
        #expect(viewport.anchor?.slot == .position(3 * columns))

        viewport.anchor(album(at: 4 * columns + 2))
        viewport.carryAnchoredAlbum(
            "a\(4 * columns + 2)",
            to: 4 * columns + 2,
            sectionId: nil
        )
        #expect(viewport.keptOffset() == albumGridRingReach + 4 * pitch)
        #expect(viewport.anchor?.shows == album(at: 4 * columns))
        #expect(viewport.anchor?.shows.takesTopSlot == false)
    }

    @Test("a new list ends the anchor")
    func releaseEndsAnchor() throws {
        let viewport = try viewport()
        viewport.anchor(album(at: 5))
        viewport.release()
        #expect(viewport.anchor == nil)
        #expect(viewport.anchorOffset == nil)
    }
}
