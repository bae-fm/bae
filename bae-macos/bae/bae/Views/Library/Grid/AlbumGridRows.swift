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
    /// The open album's detail's height, as it was last laid out; nil while
    /// the detail reads what it shows, which keeps its row closed.
    var detail: CGFloat?
}

/// Hidden placeholder cards, with and without an artist line, and a hidden
/// artist heading, whose heights the rows take: a card's past its width,
/// which every card width shares, and a heading's, which every heading
/// shares. The probe draws a heading whether or not the grid groups by
/// artist, so that the grid can lay out grouped rows in the frame it first
/// draws a grouped list.
struct AlbumGridRowHeightProbes: View {
    let cardWidth: CGFloat
    @Binding
    var heights: AlbumGridRowHeights

    var body: some View {
        ZStack(alignment: .topLeading) {
            AlbumCardPlaceholder(width: cardWidth)
                .onGeometryChange(for: CGSize.self) {
                    $0.size
                } action: { size in
                    heights.cardText = size.height - size.width
                }
            AlbumCardPlaceholder(width: cardWidth, showsArtists: false)
                .onGeometryChange(for: CGSize.self) {
                    $0.size
                } action: { size in
                    heights.cardTextWithoutArtists = size.height - size.width
                }
            MacArtistGroupHeading(
                name: "Artist",
                picture: nil,
                countLabel: BridgeCountLabel(
                    key: "core.library.album_count",
                    count: 1
                )
            )
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                heights.heading = $0
            }
        }
        .hidden()
        .accessibilityHidden(true)
        .allowsHitTesting(false)
    }
}

/// Where each row of the album grid lies in its content, worked out from
/// the rows' heights, so that every row has one place however far the grid
/// is from it, and a scroll to a slot lands on it.
///
/// A row is `columnCount` slots of the grid's layout: an artist heading's,
/// the open album's detail's, or cards. A card row has its tallest card's
/// height: a card with an artist line, or one whose row has not loaded and
/// keeps a line for it, is taller than a card without one. The open album's
/// row ends `ThemeSpace.edge` above its detail instead of a row gap above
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
    /// line, and, grouped, a heading. `showsArtists` says whether the card
    /// at a list position shows an artist line, nil while its row has not
    /// loaded.
    init?(
        layout: AlbumGridLayout,
        metrics: AlbumGridMetrics,
        heights: AlbumGridRowHeights,
        showsArtists: (Int) -> Bool?
    ) {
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
                height = heights.detail ?? 0
            case .album, .placeholder, .filler, .sectionFiller:
                let withArtists = slots.contains { index in
                    switch layout[index] {
                    case .album(let position, _, _):
                        showsArtists(position) ?? true
                    case .placeholder:
                        true
                    case .heading, .detail, .filler, .sectionFiller:
                        false
                    }
                }
                card =
                    metrics.cardWidth
                    + (withArtists ? cardText : cardTextWithoutArtists)
                let opensBelow =
                    slots.upperBound < layout.count
                    && layout[slots.upperBound].isDetail
                height = card + (opensBelow ? ThemeSpace.edge - spacing : 0)
            }
            rows.append(
                Row(slots: slots, top: top, height: height, cardHeight: card)
            )
            top += height + spacing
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
        let row = index / columnCount
        return rows.indices.contains(row) ? rows[row].top : nil
    }

    /// The scroll offset that puts the top of slot `index` `delta` points
    /// above the top of a visible area `visibleHeight` high, kept inside the
    /// content; nil when the rows hold no such slot.
    func offset(ofSlot index: Int, delta: CGFloat, visibleHeight: CGFloat)
        -> CGFloat?
    {
        guard let top = top(ofSlot: index) else { return nil }
        let end = max(
            0,
            albumGridRingReach + height + Self.bottomPadding - visibleHeight
        )
        return min(max(0, albumGridRingReach + top + delta), end)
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

        var id: AlbumGridCell.Identity { cell.id }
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
                        return Slot(
                            cell: cell,
                            frame: frame(
                                ofSlot: index,
                                in: row,
                                spansRow: cell.spansRow
                            )
                        )
                    }
                }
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

    /// A heading or the detail: drawn across its row, at its own height.
    var spansRow: Bool {
        switch self {
        case .heading, .detail: true
        case .album, .placeholder, .filler, .sectionFiller: false
        }
    }
}

/// Places each of the album grid's slots at the frame it carries
/// (`albumGridSlotFrame`), in content of the rows' whole height, so that a
/// slot's place never depends on which other slots are built.
struct AlbumGridPlacement: Layout {
    let size: CGSize

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        size
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        for subview in subviews {
            let frame = subview[AlbumGridSlotFrame.self]
            subview.place(
                at: CGPoint(
                    x: bounds.minX + frame.minX,
                    y: bounds.minY + frame.minY
                ),
                anchor: .topLeading,
                // A card takes the size the rows give it; a heading and the
                // detail take their own height, which the rows learn.
                proposal: ProposedViewSize(
                    width: frame.width,
                    height: subview[AlbumGridSlotSizesItself.self]
                        ? nil : frame.height
                )
            )
        }
    }
}

private struct AlbumGridSlotFrame: LayoutValueKey {
    static let defaultValue = CGRect.zero
}

private struct AlbumGridSlotSizesItself: LayoutValueKey {
    static let defaultValue = false
}

extension View {
    /// Where `AlbumGridPlacement` places this slot.
    /// `sizesItself` lets the slot take its own height, which the rows
    /// learn from it: the open album's detail's.
    func albumGridSlotFrame(_ frame: CGRect, sizesItself: Bool = false)
        -> some View
    {
        layoutValue(key: AlbumGridSlotFrame.self, value: frame)
            .layoutValue(key: AlbumGridSlotSizesItself.self, value: sizesItself)
    }
}

/// What the grid's rows are: when it changes, the grid keeps the slot on
/// top where it is on screen.
struct AlbumGridRowsChange: Equatable {
    let columnCount: Int
    let rows: [AlbumGridRows.Row]?
    let revision: UInt64
    /// The open album's card, under which the detail stands.
    let open: AlbumGridAnchorSlot?

    /// How far the rows reach down, which gives the content its height.
    var height: CGFloat? { rows?.last.map { $0.top + $0.height } }

    /// The card whose detail opens or closes since `old`: the open card when
    /// another album opens, else the card whose detail closes. A new place of
    /// the open card, as a new order or grouping gives it, opens and closes
    /// no detail.
    func toggledCard(since old: Self) -> AlbumGridAnchorSlot? {
        guard openAlbumId != old.openAlbumId else { return nil }
        return open ?? old.open
    }

    private var openAlbumId: String? {
        guard case .album(let albumId, _, _) = open else { return nil }
        return albumId
    }
}
