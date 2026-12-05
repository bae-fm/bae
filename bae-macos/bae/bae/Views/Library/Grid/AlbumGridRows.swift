import BaeKit
import SwiftUI

/// The heights of the album grid's rows that the column widths do not give,
/// as the grid measured them.
struct AlbumGridRowHeights: Equatable {
    /// A card's height past its width, the text under its cover, which is
    /// the same at every width: a placeholder card's, which keeps a line for
    /// each text a card shows.
    var cardText: CGFloat?
    /// The text under the cover of a card with no artist line: in a group
    /// of an artist's albums, a card whose album credits that artist alone.
    var cardTextWithoutArtists: CGFloat?
    /// An artist heading's height. Every heading has one picture and two
    /// single lines, so every heading has this height.
    var heading: CGFloat?
    /// The height of each detail, by its key, as it was last laid out once it
    /// had what it shows. A detail with no height stands closed: its row
    /// takes no room.
    var details: [String: CGFloat] = [:]
}

/// Where each row of the album grid lies in its content, worked out from
/// the rows' heights, so that every row has one place however far the grid
/// is from it, and a scroll to a slot lands on it.
///
/// A row is `columnCount` slots of the grid's layout: an artist heading's,
/// the open album's detail's, or cards. A card row has its tallest card's
/// height: a card with an artist line is taller than a card without one,
/// and core says which positions have one, so a row stands as tall before
/// its albums load as after. The open album's row ends `ThemeSpace.edge` above its detail instead of a row gap above
/// the next row. Rows are a row gap apart.
struct AlbumGridRows {
    struct Row: Equatable {
        let slots: Range<Int>
        let top: CGFloat
        let height: CGFloat
        /// The height of each card in the row; 0 in a heading's or the
        /// detail's row.
        let cardHeight: CGFloat
    }

    /// The space under the last row.
    static let bottomPadding = ThemeSpace.edge

    let columnCount: Int
    let cardWidth: CGFloat
    let rowWidth: CGFloat
    let rows: [Row]

    /// Nil until the grid has measured a card, with and without its artist
    /// line, and, grouped, a heading. The layout says whether a card shows
    /// an artist line, whether or not its row has loaded.
    init?(
        layout: AlbumGridLayout,
        metrics: AlbumGridMetrics,
        heights: AlbumGridRowHeights
    ) {
        func detailHeight(atSlot index: Int) -> CGFloat {
            layout.detailKey(atSlot: index).flatMap { heights.details[$0] } ?? 0
        }
        guard let cardText = heights.cardText,
            let cardTextWithoutArtists = heights.cardTextWithoutArtists
        else { return nil }
        let columns = metrics.columnCount
        let spacing = AlbumGridMetrics.spacing
        var rows: [Row] = []
        let count = (layout.count + columns - 1) / columns
        rows.reserveCapacity(count)
        var top: CGFloat = 0
        for row in 0..<count {
            let start = row * columns
            let slots = start..<min(start + columns, layout.count)
            let height: CGFloat
            var card: CGFloat = 0
            switch layout[start] {
            case .heading:
                guard let heading = heights.heading else { return nil }
                height = heading
            case .detail:
                height = detailHeight(atSlot: start)
            case .album, .placeholder, .filler, .sectionFiller:
                let withArtists = slots.contains {
                    layout.showsArtistLine(atSlot: $0)
                }
                card =
                    metrics.cardWidth
                    + (withArtists ? cardText : cardTextWithoutArtists)
                let opensBelow =
                    slots.upperBound < layout.count
                    && layout[slots.upperBound].isDetail
                    && detailHeight(atSlot: slots.upperBound) > 0
                height = card + (opensBelow ? ThemeSpace.edge - spacing : 0)
            }
            rows.append(
                Row(slots: slots, top: top, height: height, cardHeight: card)
            )
            // A closed detail's row takes no room, and no gap.
            top +=
                height + (layout[start].isDetail && height == 0 ? 0 : spacing)
        }
        self.columnCount = columns
        self.cardWidth = metrics.cardWidth
        self.rowWidth = metrics.rowWidth
        self.rows = rows
    }

    /// The height from the first row's top to the last row's bottom.
    var height: CGFloat {
        rows.last.map { $0.top + $0.height } ?? 0
    }

    /// The top of the row that holds slot `index`.
    func top(ofSlot index: Int) -> CGFloat? {
        row(ofSlot: index)?.top
    }

    /// The row that holds slot `index`.
    private func row(ofSlot index: Int) -> Row? {
        let row = index / columnCount
        return rows.indices.contains(row) ? rows[row] : nil
    }

    /// The height of the content the rows stand in, with the room above
    /// them for a card's ring and the padding under them.
    var contentHeight: CGFloat {
        albumGridRingReach + height + Self.bottomPadding
    }

    /// The scroll offset that puts the top of slot `index` `delta` points
    /// above the top of the visible area, where the content's end does not
    /// stop it (`AlbumGridPlace.settle`); nil when the rows hold no such
    /// slot.
    func offset(ofSlot index: Int, delta: CGFloat) -> CGFloat? {
        guard let top = top(ofSlot: index) else { return nil }
        return albumGridRingReach + top + delta
    }

    /// The index of the row whose span holds `y`: the last row past the
    /// end, and the first one above the start.
    func rowIndex(at y: CGFloat) -> Int? {
        guard !rows.isEmpty else { return nil }
        var lower = 0
        var upper = rows.count
        while lower + 1 < upper {
            let middle = (lower + upper) / 2
            if rows[middle].top <= y {
                lower = middle
            }
            else {
                upper = middle
            }
        }
        return lower
    }

    /// The rows that reach into `span`.
    func rows(in span: ClosedRange<CGFloat>) -> ArraySlice<Row> {
        guard let first = rowIndex(at: span.lowerBound),
            let last = rowIndex(at: span.upperBound)
        else { return [] }
        return rows[first...last]
    }

    /// A slot the grid builds, and where it lays it out.
    struct Slot: Identifiable {
        let cell: AlbumGridCell
        let frame: CGRect
        let id: AlbumGridCell.Identity
    }

    /// The slots of the rows that reach into `span`, each at its frame:
    /// fillers take their place and build nothing.
    func slots(of layout: AlbumGridLayout, in span: ClosedRange<CGFloat>)
        -> [Slot]
    {
        rows(in: span)
            .flatMap { row in
                row.slots.compactMap { index -> Slot? in
                    let cell = layout[index]
                    switch cell {
                    case .filler, .sectionFiller:
                        return nil
                    case .heading, .album, .placeholder, .detail:
                        var id = cell.id
                        if case .detail(let albumId) = cell {
                            guard let key = layout.detailKey(atSlot: index)
                            else {
                                preconditionFailure(
                                    "the detail of \(albumId) at slot \(index) has no key"
                                )
                            }
                            id = .detail(key)
                        }
                        return Slot(
                            cell: cell,
                            frame: frame(
                                ofSlot: index,
                                in: row,
                                spansRow: cell.spansRow
                            ),
                            id: id
                        )
                    }
                }
            }
    }

    /// Where the rows put slot `index`, nil when they hold no such slot.
    func frame(ofSlot index: Int, spansRow: Bool) -> CGRect? {
        row(ofSlot: index)
            .map {
                frame(ofSlot: index, in: $0, spansRow: spansRow)
            }
    }

    /// Where slot `index` of `row` is laid out: its column's place and a
    /// card's size, or the whole row for a heading or the detail.
    func frame(ofSlot index: Int, in row: Row, spansRow: Bool) -> CGRect {
        let column = CGFloat(index - row.slots.lowerBound)
        return CGRect(
            x: spansRow ? 0 : column * (cardWidth + AlbumGridMetrics.spacing),
            y: row.top,
            width: spansRow ? rowWidth : cardWidth,
            height: spansRow ? row.height : row.cardHeight
        )
    }
}

extension AlbumGridCell {
    var isDetail: Bool {
        if case .detail = self { return true }
        return false
    }

    /// A heading or the detail: drawn across its row.
    var spansRow: Bool {
        switch self {
        case .heading, .detail: true
        case .album, .placeholder, .filler, .sectionFiller: false
        }
    }
}
