import BaeKit
import OSLog
import SwiftUI

private let albumGridViewportLogger = Logger.bae("AlbumGridViewport")

/// A grid slot the scroll can keep on top.
enum AlbumGridSlot: Hashable {
    /// The album slot at a list position, in the group of the artist
    /// `sectionId` when the grid groups by artist.
    case position(Int, sectionId: String? = nil)
    /// The open album's detail.
    case detail(albumId: String)
}

/// What the slot the grid keeps on top shows.
enum AlbumGridAnchorSlot: Equatable {
    /// The card of the album `albumId` at a list position, in the group of
    /// the artist `sectionId` when the grid groups by artist. The grid
    /// follows the album to its new position, as core places it, when rows
    /// come or go above it.
    case album(albumId: String, position: Int, sectionId: String?)
    /// The placeholder at a list position, whose row has not loaded.
    case placeholder(position: Int, sectionId: String?)
    /// The open album's detail.
    case detail(albumId: String)

    var slot: AlbumGridSlot {
        switch self {
        case .album(_, let position, let sectionId),
            .placeholder(let position, let sectionId):
            .position(position, sectionId: sectionId)
        case .detail(let albumId):
            .detail(albumId: albumId)
        }
    }
}

/// The slot the grid keeps where it is on screen, and how far the scroll
/// stands past the slot's top.
struct AlbumGridAnchor: Equatable {
    let shows: AlbumGridAnchorSlot
    var delta: CGFloat
    /// Whether the anchor names an album at its place in a new list, where
    /// the album can stand anywhere in its row: the next keep moves the
    /// anchor to the first slot of the row on top.
    var takesTopSlot = false

    var slot: AlbumGridSlot { shows.slot }
}

/// Where the grid's scroll view stands: its content offset, the height it
/// shows, and the offsets its content scrolls between.
struct AlbumGridScroll: Equatable {
    var offset: CGFloat = 0
    var visibleHeight: CGFloat = 0
    /// The offsets the scroll moves between: from the content's top at the
    /// top of the visible area to its bottom at the bottom.
    var offsets: ClosedRange<CGFloat> = 0...0

    /// The content's height, from its top to its bottom.
    var contentHeight: CGFloat {
        offsets.upperBound - offsets.lowerBound + visibleHeight
    }
}

/// The track row and scroll bounds measured in one content layout.
struct PlacedTrackRow: Equatable {
    let trackId: String
    let frame: CGRect
    let scroll: AlbumGridScroll

    /// The offset showing the whole row, or nil if it is already visible, or
    /// as far into view as the scroll can bring it.
    var scrollOffset: CGFloat? {
        let height = scroll.visibleHeight
        if frame.minY > scroll.offset - 0.5,
            frame.maxY < scroll.offset + height + 0.5
        {
            return nil
        }
        let target =
            frame.height > height ? frame.minY : frame.midY - height / 2
        let clamped = target.clamped(to: scroll.offsets)
        return abs(clamped - scroll.offset) < 0.5 ? nil : clamped
    }
}

/// Where the grid's scroll stands, the slot it keeps where it is on screen
/// as the rows change, and how far the grid has come in showing the album
/// the person asked to see.
///
/// A reference the view holds rather than view state: the scroll reports on
/// every scrolled frame, and nothing the grid draws reads it.
@MainActor
final class AlbumGridViewport {
    private(set) var scroll = AlbumGridScroll()
    /// The slot on top: the one the person last scrolled to, or a reveal
    /// scrolled to. A change of the rows, such as a new column count, rows
    /// coming or going above it, or the open album's detail growing, keeps
    /// it where it is; a new column count puts it on top.
    private(set) var anchor: AlbumGridAnchor?
    /// The offset the grid's own last scroll asked for, until the scroll
    /// view reports it: a scroll the grid asked for keeps the anchor.
    private var asked: CGFloat?
    /// The offset the scroll stands at, by the last report of it: the scroll
    /// view's own, or the revealed row's layout. When several layouts run in
    /// one frame, SwiftUI can leave the last change of any of them
    /// unreported.
    private var standingOffset: CGFloat = 0
    /// The row of the track the reveal names, while it is laid out.
    private var revealRow: PlacedTrackRow?
    /// How far the grid's scroll to the revealed album has come, so the
    /// track's row is measured where that scroll stops, not on the way
    /// there; nil while the grid scrolls for no reveal.
    private var revealScroll: RevealScroll?
    /// What the scroll view is doing: a scroll is on its way until this is
    /// idle again.
    private var phase: ScrollPhase = .idle
    /// The rows the grid last laid out, and the slots they hold.
    private var rows: AlbumGridRows?
    private var layout: AlbumGridLayout?

    private enum RevealScroll: Equatable {
        /// Scrolling the album's card to the top, at this offset.
        case toAlbum(CGFloat)
        /// The scroll has come to rest at the album.
        case atAlbum
        /// Scrolling the track's row into view.
        case toRow
    }

    /// Takes the scroll view's report, and returns the offset that keeps the
    /// anchor where it is when the report may have moved it; the grid's
    /// scroll to it does nothing when the scroll stands there.
    ///
    /// The scroll view leaves the offset where it is when the content or
    /// the visible area changes size, unless the offset no longer fits, and
    /// a scroll the grid asks for applies against the content's old size; so
    /// when the content's height changes, the grid puts the anchor back. A
    /// move while the scroll view scrolls, or one with no scroll of the
    /// grid's on its way that no change of the content's height clamps, is
    /// the person's, and the slot it brings on top, by `topSlot`, is the
    /// anchor from then on. A change of the visible area's height alone, as
    /// the header above the grid collapsing makes, leaves the content where
    /// it is, or clamps the offset when the content's end comes into view:
    /// the person then sees another slot on top, and it is the anchor.
    @discardableResult
    func setScroll(_ new: AlbumGridScroll) -> CGFloat? {
        let old = scroll
        scroll = new
        standingOffset = new.offset
        let reshaped = new.offsets != old.offsets
        let resized = abs(new.contentHeight - old.contentHeight) >= 0.5
        let moved = abs(new.offset - old.offset) >= 0.5
        let reachedAsked = asked.map { abs(new.offset - $0) < 0.5 } ?? false
        if reachedAsked {
            asked = nil
        }
        let clamped =
            new.offset <= new.offsets.lowerBound
            || new.offset >= new.offsets.upperBound
        let scrolling = phase != .idle
        if moved, !reachedAsked,
            scrolling || (asked == nil && !(resized && clamped))
        {
            asked = nil
            anchor = topSlot()
            return nil
        }
        guard (reshaped && resized) || (moved && asked != nil) else {
            return nil
        }
        return anchorOffset
    }

    /// The rows the grid lays out, and the slots they hold.
    func lay(_ rows: AlbumGridRows?, of layout: AlbumGridLayout) {
        self.rows = rows
        self.layout = layout
    }

    /// The slot on top: the first album's or the detail's in the top row,
    /// or in the row under it when more than half of the top row is
    /// scrolled past, with how far the scroll stands past that slot's top.
    func topSlot(at offset: CGFloat? = nil) -> AlbumGridAnchor? {
        let offset = offset ?? scroll.offset
        guard let rows, let layout,
            var index = rows.rowIndex(at: offset - albumGridRingReach)
        else { return nil }
        let past = offset - albumGridRingReach - rows.rows[index].top
        if past > rows.rows[index].height / 2, index + 1 < rows.rows.count {
            index += 1
        }
        for row in rows.rows[index...].prefix(3) {
            for slot in row.slots {
                let delta = offset - albumGridRingReach - row.top
                switch layout[slot] {
                case .album(let position, let albumId, let sectionId):
                    return AlbumGridAnchor(
                        shows: .album(
                            albumId: albumId,
                            position: position,
                            sectionId: sectionId
                        ),
                        delta: delta
                    )
                case .placeholder(let position, let sectionId):
                    return AlbumGridAnchor(
                        shows: .placeholder(
                            position: position,
                            sectionId: sectionId
                        ),
                        delta: delta
                    )
                case .detail(let albumId):
                    return AlbumGridAnchor(
                        shows: .detail(albumId: albumId),
                        delta: delta
                    )
                case .heading, .filler, .sectionFiller:
                    continue
                }
            }
        }
        return nil
    }

    /// The offset that puts `slot`'s top `delta` points above the top, kept
    /// inside the content; nil when the rows hold no such slot.
    func offset(of slot: AlbumGridSlot, delta: CGFloat = 0) -> CGFloat? {
        guard let rows, let index = layout?.index(of: slot) else { return nil }
        return rows.offset(
            ofSlot: index,
            delta: delta,
            visibleHeight: scroll.visibleHeight
        )
    }

    /// The offset that keeps the anchor where it is on screen, nil without
    /// one or once its slot has left the rows.
    var anchorOffset: CGFloat? {
        anchor.flatMap { offset(of: $0.slot, delta: $0.delta) }
    }

    /// The offset that keeps the anchor where it is on screen as the rows
    /// change. An anchor on an album at its place in a new list moves, at
    /// that offset, to the first slot of the row on top, as a scroll to it
    /// would leave the anchor.
    func keptOffset() -> CGFloat? {
        guard let anchor, let offset = anchorOffset else { return nil }
        if anchor.takesTopSlot {
            // The anchor's album stands in the row at `offset`, so that row
            // holds a slot to take.
            if let top = topSlot(at: offset) {
                self.anchor = top
            }
            else {
                albumGridViewportLogger.error(
                    "No slot on top at offset \(offset), where the rows hold the anchor \(String(describing: anchor.slot)); the grid keeps the album as its anchor"
                )
                self.anchor?.takesTopSlot = false
            }
        }
        return offset
    }

    /// Ends the anchor: a new list holds no slot the anchor names.
    func release() {
        anchor = nil
    }

    /// The anchored album stands at `position`, in the group of the artist
    /// `sectionId`, in a new list: the anchor follows it there, and the next
    /// keep moves the anchor to the first slot of the album's row.
    func carryAnchoredAlbum(
        _ albumId: String,
        to position: Int,
        sectionId: String?
    ) {
        moveAnchoredAlbum(albumId, to: position, sectionId: sectionId)
        if case .album(albumId, _, _) = anchor?.shows {
            anchor?.takesTopSlot = true
        }
    }

    /// Keeps `shows` on top from now on.
    func anchor(_ shows: AlbumGridAnchorSlot) {
        anchor = AlbumGridAnchor(shows: shows, delta: 0)
    }

    /// Core places the anchored album at `position`, in the group of the
    /// artist `sectionId`: the anchor follows it there. Nothing changes
    /// when the anchor shows another album, or no album.
    func moveAnchoredAlbum(
        _ albumId: String,
        to position: Int,
        sectionId: String?
    ) {
        guard let anchor, case .album(albumId, _, _) = anchor.shows else {
            return
        }
        self.anchor = AlbumGridAnchor(
            shows: .album(
                albumId: albumId,
                position: position,
                sectionId: sectionId
            ),
            delta: anchor.delta,
            takesTopSlot: anchor.takesTopSlot
        )
    }

    /// Keeps the slot on top where it is on screen from now on.
    func anchorTopSlot() {
        anchor = topSlot()
    }

    /// The anchor as it stands for rows of a new column count: on top.
    func putAnchorOnTop() {
        anchor?.delta = 0
    }

    /// The grid scrolls to `offset`; a report of it keeps the anchor.
    func scrolls(to offset: CGFloat) {
        asked = offset
    }

    /// Takes the revealed track's row as a layout placed it, with where that
    /// layout had the scroll. Returns whether this brings the grid to the
    /// revealed album: the layout has the scroll at the album's offset,
    /// which the scroll view may not have reported.
    func placeRevealedRow(_ row: PlacedTrackRow?) -> Bool {
        revealRow = row
        guard let row else { return false }
        standingOffset = row.scroll.offset
        return revealArrivedInPlace()
    }

    /// The grid scrolls the revealed album's card to `offset`. Returns
    /// whether the scroll stands there already, where the scroll moves
    /// nothing: the grid is at the album.
    func revealScrolls(to offset: CGFloat) -> Bool {
        revealScroll = .toAlbum(offset)
        return revealArrivedInPlace()
    }

    /// Takes the scroll view's new phase. Returns whether this brings the
    /// grid to the revealed album: the scroll view comes to rest there.
    func setPhase(_ new: ScrollPhase) -> Bool {
        phase = new
        return revealArrivedInPlace()
    }

    /// Returns whether the scroll to the revealed album, or a scroll it did
    /// not need, has just brought the grid there: the scroll stands at the
    /// album's offset while the scroll view is idle.
    func revealArrivedInPlace() -> Bool {
        guard phase == .idle,
            case .toAlbum(let offset) = revealScroll,
            abs(offset - standingOffset) < 0.5
        else { return false }
        revealScroll = .atAlbum
        return true
    }

    /// `trackId`'s row, laid out; `arrived` asks only once the grid has
    /// scrolled to the revealed album, from then on through its scroll to
    /// the row.
    func revealedRow(of trackId: String, arrived: Bool = false)
        -> PlacedTrackRow?
    {
        guard let revealRow, revealRow.trackId == trackId else { return nil }
        guard arrived else { return revealRow }
        switch revealScroll {
        case .atAlbum, .toRow:
            return revealRow
        case .toAlbum, nil:
            return nil
        }
    }

    /// The grid scrolls the revealed track's row into view, and measures the
    /// row again wherever it lays it out next.
    func revealScrollsToRow() {
        revealScroll = .toRow
    }

    /// The grid has shown what the reveal names, or starts showing it again:
    /// no scroll of the reveal's is on its way.
    func endRevealScroll() {
        revealScroll = nil
    }
}

extension CGFloat {
    fileprivate func clamped(to range: ClosedRange<CGFloat>) -> CGFloat {
        Swift.min(Swift.max(self, range.lowerBound), range.upperBound)
    }
}
