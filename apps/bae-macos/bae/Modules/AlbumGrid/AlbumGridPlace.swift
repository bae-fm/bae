import BaeKit
import CoreGraphics
import MacServices
import os.log

private let albumGridPlaceLogger = Logger.bae("AlbumGridPlace")

/// A slot the grid keeps on top, and how far the scroll stands past its top.
/// What the person sees of a slot is
/// `screenY(slot) = top(slot) - offset`: the rows' places and the scroll's
/// offset.
struct AlbumGridScrollState: Equatable {
    /// The slot kept where it is on screen; nil until the person scrolls or
    /// a change names one.
    var anchor: AlbumGridAnchor?
    /// The scroll's offset, as the grid last set it or the person left it.
    var offset: CGFloat = 0
}

/// The grid's area under the window's title bar: the library's heading at
/// its top, as tall as its collapse makes it, and the grid's scroll view under
/// it, which reaches `albumGridRingReach` up over the heading's last points.
/// The heading collapses as the grid scrolls through its first points, so the
/// height the scroll view shows depends on the scroll offset.
struct AlbumGridArea: Equatable {
    /// The area's height, the heading's included.
    let height: CGFloat
    /// The heading's height at its full size.
    let openHeading: CGFloat
    /// The heading's height once it has collapsed.
    let collapsedHeading: CGFloat
    /// The screen's pixels per point, nil while the grid has no window.
    let scale: CGFloat?

    /// The heading's height at `collapse`, 0 at its full size and 1
    /// collapsed: the grid moves the heading between its two heights in a
    /// straight line, as it moves the cards, in whole pixels. The scroll
    /// view stands under the heading, and AppKit moves a scroll view's offset
    /// to whole pixels of the window: a scroll view that started between two
    /// pixels would move the offset the grid set. With no window there are no
    /// pixels to round to.
    func headingHeight(collapse: CGFloat) -> CGFloat {
        HeaderCollapse.between(openHeading, collapsedHeading, at: collapse)
            .inWholePixels(at: scale)
    }

    /// The height the scroll view shows under the heading at `collapse`.
    func visibleHeight(collapse: CGFloat) -> CGFloat {
        height - headingHeight(collapse: collapse) + albumGridRingReach
    }
}

/// What the grid sets for its rows: its content's height, the offset that
/// keeps the anchor where it is on screen, how far the heading collapses at
/// that offset, and the span of the rows to build.
struct AlbumGridPlaced: Equatable {
    let contentHeight: CGFloat
    let offset: CGFloat
    /// How far the heading above the grid collapses at `offset`.
    let collapse: CGFloat
    /// The span of the rows, from the top of the first row, whose slots the
    /// grid builds: the visible area and a margin around it.
    let builtSpan: ClosedRange<CGFloat>
}

/// The events that change which slot the grid keeps on top. A change of the
/// rows is no event: `place` puts the anchor where it belongs in them.
enum AlbumGridEvent: Equatable {
    /// The scroll stands at `offset` whoever moved it: the person, or a
    /// change of the visible height that clamped it.
    case scrolled(offset: CGFloat)
    /// A reveal or a click names the slot to keep, `delta` points past its top.
    case anchored(AlbumGridAnchorSlot, delta: CGFloat)
    /// The rows have another column count: the anchor goes on top.
    case columnsChanged
    /// A new list holds no slot the anchor names.
    case released
    /// Core places `card` at `position`, in the group of the artist
    /// `sectionId`. An anchor on `card` follows it there, and moves to the
    /// first slot of its row once the rows hold it when `takesTopSlot`. An
    /// album's card in one artist's group is another card than its card in
    /// the next, so an anchor on that one stays.
    case albumMoved(
        card: BridgeAlbumCard,
        position: Int,
        sectionId: String?,
        takesTopSlot: Bool
    )
}

/// The pure core of the grid's scroll: no SwiftUI and no AppKit, only values
/// and functions.
enum AlbumGridPlace {
    /// Where the grid puts its content and scroll for `state` over `rows`
    /// in `area`: the anchor at the place it had on screen, or the offset in
    /// `state` when the rows hold no slot the anchor names, as far as the
    /// content's start and end allow, with the heading collapsed as far as
    /// that offset collapses it.
    static func place(
        _ state: AlbumGridScrollState,
        rows: AlbumGridRows,
        layout: AlbumGridLayout,
        area: AlbumGridArea
    ) -> AlbumGridPlaced {
        let anchored = state.anchor.flatMap { anchor in
            let offset = layout.index(of: anchor.slot)
                .flatMap { rows.offset(ofSlot: $0, delta: anchor.delta) }
            if offset == nil {
                albumGridPlaceLogger.warning(
                    "The rows hold no place for the slot on top, \(String(describing: anchor.slot)); the scroll stays at its offset"
                )
            }
            return offset
        }
        let settled = settle(
            anchored ?? state.offset,
            contentHeight: rows.contentHeight,
            area: area
        )
        return AlbumGridPlaced(
            contentHeight: rows.contentHeight,
            offset: settled.offset,
            collapse: settled.collapse,
            builtSpan: builtSpan(
                offset: settled.offset,
                visibleHeight: area.visibleHeight(collapse: settled.collapse)
            )
        )
    }

    /// How far the heading collapses with the grid scrolled `offset` points.
    static func collapse(atOffset offset: CGFloat) -> CGFloat {
        CGFloat(HeaderCollapse.progress(atOffset: Double(offset)))
    }

    /// The offset nearest `target` that the content's start and end allow in
    /// `area`, and how far the heading collapses there. The heading collapses
    /// as the offset grows, and the room it gives the scroll view moves the
    /// content's end, which stops the offset: the two are worked out
    /// together. The offset the end allows shrinks as the heading collapses,
    /// so `collapse(atOffset: offset(at: c)) - c` falls as the collapse `c`
    /// grows, and is 0 at one collapse, which halving the range finds.
    static func settle(
        _ target: CGFloat,
        contentHeight: CGFloat,
        area: AlbumGridArea
    ) -> (offset: CGFloat, collapse: CGFloat) {
        func offset(at collapse: CGFloat) -> CGFloat {
            let end = contentHeight - area.visibleHeight(collapse: collapse)
            return min(max(0, target), max(0, end))
        }
        func excess(_ collapse: CGFloat) -> CGFloat {
            self.collapse(atOffset: offset(at: collapse)) - collapse
        }
        if excess(0) <= 0 { return (offset(at: 0), 0) }
        if excess(1) >= 0 { return (offset(at: 1), 1) }
        var low: CGFloat = 0
        var high: CGFloat = 1
        // Each step halves the range: 30 leave it under a billionth.
        for _ in 0..<30 {
            let middle = (low + high) / 2
            if excess(middle) > 0 {
                low = middle
            }
            else {
                high = middle
            }
        }
        let collapse = (low + high) / 2
        return (offset(at: collapse), collapse)
    }

    /// The span of the rows to build around `offset`: whole steps of half a
    /// screen, so that the span changes only once the scroll has gone half a
    /// screen, and the visible area stays three quarters of a screen inside it.
    static func builtSpan(offset: CGFloat, visibleHeight: CGFloat)
        -> ClosedRange<CGFloat>
    {
        let height = max(visibleHeight, 1)
        let step = height / 2
        let top = offset - albumGridRingReach
        let base = (top / step).rounded(.down) * step
        return (base - height * 0.75)...(base + height * 2.25)
    }

    /// The slot on top at `offset` in the rows' own places: the first album's
    /// or the detail's in the top row, or in the row under it when more than
    /// half of the top row is scrolled past, with how far the offset stands
    /// past that slot's top. The detail stays on top while any of it covers
    /// the top, since it can stand taller than the screen.
    static func topSlot(
        rows: AlbumGridRows,
        layout: AlbumGridLayout,
        at offset: CGFloat
    ) -> AlbumGridAnchor? {
        // The first row that ends below the offset: in the gap under a row,
        // the row after it.
        let scrolled = offset - albumGridRingReach
        var index = (0..<rows.rowCount)
            .partitionPoint {
                let row = rows.row(at: $0)
                return row.top + row.height <= scrolled
            }
        guard index < rows.rowCount else { return nil }
        let top = rows.rows[index]
        let past = offset - albumGridRingReach - top.top
        if past > top.height / 2, index + 1 < rows.rows.count,
            !layout[top.slots.lowerBound].isDetail
        {
            index += 1
        }
        for row in rows.rows[index...].prefix(3) {
            for slot in row.slots {
                if let shows = AlbumGridAnchorSlot(layout[slot]) {
                    return AlbumGridAnchor(
                        shows: shows,
                        delta: offset - albumGridRingReach - row.top
                    )
                }
            }
        }
        return nil
    }

    /// `state` after `event`, over `rows`. The anchor's place on screen
    /// never changes by an event that is not a scroll or names another slot.
    static func step(
        _ state: AlbumGridScrollState,
        _ event: AlbumGridEvent,
        rows: AlbumGridRows?,
        layout: AlbumGridLayout?
    ) -> AlbumGridScrollState {
        var next = state
        switch event {
        case .scrolled(let offset):
            next.offset = offset
            if let rows, let layout,
                let top = topSlot(
                    rows: rows,
                    layout: layout,
                    at: offset
                )
            {
                next.anchor = top
            }
        case .anchored(let shows, let delta):
            next.anchor = AlbumGridAnchor(shows: shows, delta: delta)
        case .columnsChanged:
            next.anchor?.delta = 0
        case .released:
            next.anchor = nil
        case .albumMoved(let card, let position, let sectionId, let takes):
            guard let anchor = state.anchor,
                case .album(card.albumId, _, card.sectionId, _) = anchor.shows
            else { break }
            next.anchor = AlbumGridAnchor(
                shows: .album(
                    albumId: card.albumId,
                    position: position,
                    sectionId: sectionId,
                    takesTopSlot: takes || anchor.shows.takesTopSlot
                ),
                delta: anchor.delta
            )
        }
        return next
    }

    /// `anchor`, with the album of its placeholder once that row has loaded,
    /// as after a drag of the scroll bar's thumb to rows the list had yet to
    /// read.
    static func takingLoaded(
        _ anchor: AlbumGridAnchor,
        layout: AlbumGridLayout
    ) -> AlbumGridAnchor {
        guard case .placeholder = anchor.shows,
            let index = layout.index(of: anchor.slot),
            let shows = AlbumGridAnchorSlot(layout[index])
        else { return anchor }
        return AlbumGridAnchor(shows: shows, delta: anchor.delta)
    }

    /// `anchor`, once the rows hold an album carried into a new list: at the
    /// first slot of its row the grid can keep on top, a slot before it in
    /// the row or else its own. A row starts at a multiple of `columns`.
    static func firstOfRow(
        _ anchor: AlbumGridAnchor,
        rows: AlbumGridRows,
        layout: AlbumGridLayout
    ) -> AlbumGridAnchor {
        guard anchor.shows.takesTopSlot,
            let index = layout.index(of: anchor.slot)
        else { return anchor }
        let columns = rows.columnCount
        for slot in (index - index % columns)..<index {
            if let shows = AlbumGridAnchorSlot(layout[slot]) {
                return AlbumGridAnchor(shows: shows, delta: anchor.delta)
            }
        }
        return AlbumGridAnchor(shows: anchor.shows.settled, delta: anchor.delta)
    }
}
