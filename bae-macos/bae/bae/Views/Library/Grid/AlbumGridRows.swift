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
    /// An artist heading's height. Every heading has one picture and a
    /// single line, so every heading has this height.
    var heading: CGFloat?
    /// The pinned strip's height, which every artist's strip shares.
    var pinned: CGFloat?
    /// The height of each detail, by its key, as it was last laid out once it
    /// had what it shows. A detail with no height stands closed: its row
    /// takes no room.
    var details: [String: CGFloat] = [:]
}

/// The grid's slots and the sizes of its columns at one column count: the
/// metrics give the column count, and the layout is built at it.
struct AlbumGridFit {
    let metrics: AlbumGridMetrics
    let layout: AlbumGridLayout

    /// The fit of `metrics`, with the layout `layout` builds at their
    /// column count.
    init(
        metrics: AlbumGridMetrics,
        layout: (_ columnCount: Int) -> AlbumGridLayout
    ) {
        self.metrics = metrics
        self.layout = layout(metrics.columnCount)
    }
}

/// Where each row of the album grid lies in its content, worked out from
/// the rows' heights, so that every row has one place however far the grid
/// is from it, and a scroll to a slot lands on it.
///
/// A row is `columnCount` slots of the grid's layout: an artist heading's,
/// the open album's detail's, or cards. A card row has its tallest card's
/// height: a card with an artist line is taller than a card without one,
/// and core says which positions have one, so a row stands as tall before
/// its albums load as after. The open album's row ends `ThemeSpace.edge`
/// above its detail instead of a row gap above the next row. Rows are a row
/// gap apart.
///
/// The rows hold no list of rows: a row's top is the sum of the heights
/// above it, which the list's shape (`AlbumGridShape`) gives as counts of
/// headings, card rows with an artist line and card rows without one, and
/// the details above it add to. So the rows answer for any row, and finding
/// the row at a height is a binary search, at any length of list.
struct AlbumGridRows: Equatable {
    struct Row: Equatable {
        let slots: Range<Int>
        let top: CGFloat
        let height: CGFloat
        /// The height of each card in the row; 0 in a heading's or the
        /// detail's row.
        let cardHeight: CGFloat
    }

    /// The row of a detail the layout holds, and the detail's height: 0
    /// while it stands closed, when its row takes no room and no gap.
    private struct DetailRow: Equatable {
        let row: Int
        let height: CGFloat
    }

    /// What a row is.
    private enum Kind {
        case heading
        case detail(height: CGFloat)
        case cards(showArtistLine: Bool)
    }

    /// The space under the last row.
    static let bottomPadding = ThemeSpace.edge

    let columnCount: Int
    let cardWidth: CGFloat
    let rowWidth: CGFloat
    /// The rows, the details' among them.
    let rowCount: Int
    private let shape: AlbumGridShape
    private let slotCount: Int
    /// A card's height with an artist line, and without one.
    private let artistLineCard: CGFloat
    private let plainCard: CGFloat
    private let heading: CGFloat
    /// The rows of the details the layout holds, in order.
    private let detailRows: [DetailRow]

    /// Nil until the grid has measured a card, with and without its artist
    /// line, and a heading when it shows one. The layout says whether a card
    /// shows an artist line, whether or not its row has loaded.
    init?(fit: AlbumGridFit, heights: AlbumGridRowHeights) {
        guard let cardText = heights.cardText,
            let cardTextWithoutArtists = heights.cardTextWithoutArtists
        else { return nil }
        let layout = fit.layout
        let metrics = fit.metrics
        let heading: CGFloat
        switch layout.shape.groups {
        case .sections(let groups) where !groups.sections.isEmpty:
            guard let measured = heights.heading else { return nil }
            heading = measured
        case .flat, .sections:
            heading = 0
        }
        let columns = metrics.columnCount
        self.columnCount = columns
        self.cardWidth = metrics.cardWidth
        self.rowWidth = metrics.rowWidth
        self.shape = layout.shape
        self.slotCount = layout.count
        self.artistLineCard = metrics.cardWidth + cardText
        self.plainCard = metrics.cardWidth + cardTextWithoutArtists
        self.heading = heading
        self.detailRows = layout.details.map {
            DetailRow(
                row: $0.slot / columns,
                height: heights.details[$0.key] ?? 0
            )
        }
        self.rowCount = AlbumGridShape.rowCount(
            of: layout.count,
            columns: columns
        )
    }

    /// The height from the first row's top to the last row's bottom.
    var height: CGFloat {
        guard rowCount > 0 else { return 0 }
        let last = row(at: rowCount - 1)
        return last.top + last.height
    }

    /// Every row, each worked out as it is read.
    var rows: Rows { Rows(grid: self) }

    /// The rows of the grid, by index.
    struct Rows: RandomAccessCollection {
        let grid: AlbumGridRows

        var startIndex: Int { 0 }
        var endIndex: Int { grid.rowCount }

        subscript(index: Int) -> Row {
            grid.row(at: index)
        }
    }

    /// Row `index`.
    func row(at index: Int) -> Row {
        let kind = kind(ofRow: index)
        let height: CGFloat
        var card: CGFloat = 0
        switch kind {
        case .heading:
            height = heading
        case .detail(let detail):
            height = detail
        case .cards(let showArtistLine):
            card = showArtistLine ? artistLineCard : plainCard
            let opensBelow = (detail(atRow: index + 1)?.height ?? 0) > 0
            height =
                card
                + (opensBelow ? ThemeSpace.edge - AlbumGridMetrics.spacing : 0)
        }
        let start = index * columnCount
        return Row(
            slots: start..<min(start + columnCount, slotCount),
            top: top(ofRow: index),
            height: height,
            cardHeight: card
        )
    }

    /// The detail in row `row`, when one is.
    private func detail(atRow row: Int) -> DetailRow? {
        detailRows.first { $0.row == row }
    }

    /// The index of row `row` among the rows before any detail opens.
    private func baseRow(_ row: Int) -> Int {
        row - detailRows.prefix { $0.row < row }.count
    }

    private func kind(ofRow row: Int) -> Kind {
        if let detail = detail(atRow: row) {
            return .detail(height: detail.height)
        }
        let base = baseRow(row)
        let headings = shape.headingRows(before: base + 1)
        if headings > shape.headingRows(before: base) {
            return .heading
        }
        let card = base - headings
        return .cards(
            showArtistLine: shape.artistLineRows(amongFirst: card + 1)
                > shape.artistLineRows(amongFirst: card)
        )
    }

    /// The top of row `row`: the rows before any detail opens above it, a
    /// gap after each, and each detail above it with the edge over it. A
    /// detail that stands closed adds nothing.
    private func top(ofRow row: Int) -> CGFloat {
        let spacing = AlbumGridMetrics.spacing
        let base = baseRow(row)
        let headings = shape.headingRows(before: base)
        let cards = base - headings
        let artistLines = shape.artistLineRows(amongFirst: cards)
        var top =
            CGFloat(base) * spacing + CGFloat(headings) * heading
            + CGFloat(artistLines) * artistLineCard
            + CGFloat(cards - artistLines) * plainCard
        for detail in detailRows where detail.row < row && detail.height > 0 {
            top += ThemeSpace.edge + detail.height
        }
        if let detail = detail(atRow: row), detail.height > 0 {
            top += ThemeSpace.edge - spacing
        }
        return top
    }

    /// The top of the row that holds slot `index`.
    func top(ofSlot index: Int) -> CGFloat? {
        row(ofSlot: index)?.top
    }

    /// The row that holds slot `index`.
    private func row(ofSlot index: Int) -> Row? {
        let row = index / columnCount
        return (0..<rowCount).contains(row) ? self.row(at: row) : nil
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
        guard rowCount > 0 else { return nil }
        var lower = 0
        var upper = rowCount
        while lower + 1 < upper {
            let middle = (lower + upper) / 2
            if top(ofRow: middle) <= y {
                lower = middle
            }
            else {
                upper = middle
            }
        }
        return lower
    }

    /// The rows that reach into `span`.
    func rows(in span: ClosedRange<CGFloat>) -> [Row] {
        guard let first = rowIndex(at: span.lowerBound),
            let last = rowIndex(at: span.upperBound)
        else { return [] }
        return (first...last).map(row(at:))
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
