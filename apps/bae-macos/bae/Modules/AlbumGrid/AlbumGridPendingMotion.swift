import BaeKit
import CoreGraphics

/// An animated change that has begun, and has not yet reached the grid's
/// rows: the rows and slots as they stood.
struct AlbumGridPendingMotion {
    /// The side pane's toggle began the change.
    let sidePaneMoved: Bool
    let drawn: AlbumGridDrawn?
    /// The list those rows are of.
    let list: ObjectIdentifier?
    /// The scroll offset, and the part of the document the scroll view
    /// showed.
    let offset: CGFloat
    let shownSpan: ClosedRange<CGFloat>
    /// The frame of each slot in the document.
    let shown: [AlbumGridCell.Identity: CGRect]
    /// The change that began the animated change has reached the rows.
    var armed = false

    /// What core starts the change's motion from, with the rows of `names`,
    /// of `list`, next; nil when the grid had drawn no rows.
    func before(_ names: AlbumGridNames, of list: ObjectIdentifier)
        -> BridgeAlbumGridBefore?
    {
        guard let drawn else { return nil }
        let change: BridgeAlbumGridChange =
            if list != self.list {
                .order
            }
            else if drawn.names.model.listed == names.model.listed {
                .same
            }
            else {
                .albums
            }
        let was = drawn.names.detail
        let now = names.detail
        return BridgeAlbumGridBefore(
            laid: drawn.laid,
            offset: offset,
            shown: BridgeAlbumGridSpan(
                top: shownSpan.lowerBound - albumGridRingReach,
                bottom: shownSpan.upperBound - albumGridRingReach
            ),
            change: change,
            sidePaneMoved: sidePaneMoved,
            // In one list, a detail at another position is of another card.
            detailSwitched: was?.albumId != now?.albumId
                || (change == .same && was?.position != now?.position),
            detailStood: now.flatMap { detail in
                let cell = AlbumGridCell.detail(albumId: detail.albumId)
                return place(of: names.id(of: cell), showing: cell)
                    .map { BridgeAlbumGridRect($0.inRows) }
            },
            cardAboveDetail: cardAboveDetail(in: names)
        )
    }

    /// The position `names` has for the card that the drawn detail stood
    /// under; nil when there was none, or the list's window no longer holds
    /// it.
    private func cardAboveDetail(in names: AlbumGridNames) -> UInt64? {
        guard let drawn, let card = drawn.laid.cardAboveDetail() else {
            return nil
        }
        let id = drawn.names.id(of: drawn.names.cell(.card(position: card)))
        return names.position(of: id, near: Int(card)).map(UInt64.init)
    }

    /// Where the slot `id`, which shows `cell`, stood in the document before
    /// the change: where the slot the grid had built stood, else where the
    /// old rows put it, off screen or not; nil when the old rows hold no
    /// such slot.
    func place(of id: AlbumGridCell.Identity, showing cell: AlbumGridCell)
        -> CGRect?
    {
        if let shown = shown[id] { return shown }
        guard let drawn, let place = drawn.names.place(showing: cell),
            // The old rows hold the card at the place of its list position,
            // and only when the same album stood there.
            cell.isDetail
                || drawn.names.id(of: drawn.names.cell(place)) == id
        else { return nil }
        return drawn.frame(of: place)?.inDocument
    }
}

/// Where the grid places the library's heading above it in one pass: how far
/// the heading has collapsed, 0 at its full size and 1 collapsed, and the
/// space left of the library's capped column, which lines the heading's left
/// edge up with the first column of cards.
struct AlbumGridHeadingPlace: Equatable {
    let collapse: CGFloat
    let inset: CGFloat
}
