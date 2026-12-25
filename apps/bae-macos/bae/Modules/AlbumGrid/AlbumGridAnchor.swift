import BaeKit
import CoreGraphics
import os.log

private let albumGridAnchorLogger = Logger.bae("AlbumGridAnchor")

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

    /// What `cell` shows, when the grid can keep it on top: an album's
    /// card, a placeholder or the detail, never a heading.
    init?(_ cell: AlbumGridCell) {
        switch cell {
        case .album(let position, let albumId, let sectionId):
            self = .album(
                albumId: albumId,
                position: position,
                sectionId: sectionId
            )
        case .placeholder(let position, let sectionId):
            self = .placeholder(position: position, sectionId: sectionId)
        case .detail(let albumId):
            self = .detail(albumId: albumId)
        case .heading:
            return nil
        }
    }

    /// The album's card this slot shows, none for a placeholder or the
    /// detail.
    var card: BridgeAlbumCard? {
        guard case .album(let albumId, _, let sectionId) = self
        else { return nil }
        return BridgeAlbumCard(albumId: albumId, sectionId: sectionId)
    }

    /// The album whose detail this slot is, none for a card or a placeholder.
    var detailAlbumId: String? {
        guard case .detail(let albumId) = self else { return nil }
        return albumId
    }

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

    var slot: AlbumGridSlot { shows.slot }
}

/// A slot the grid keeps on top, and how far the scroll stands past its top.
/// What the person sees of a slot is
/// `screenY(slot) = top(slot) - offset`: the rows' places and the scroll's
/// offset.
struct AlbumGridScrollState: Equatable {
    /// The slot kept where it is on screen; nil until the person scrolls or
    /// a change names one.
    private(set) var anchor: AlbumGridAnchor?
    /// The anchor that the content's end kept a change of the columns' width
    /// from reaching. The next change of the width starts from it, so that a
    /// width that comes back shows the place the person left. The grid follows
    /// where core places its card. The person keeping another slot, or another
    /// list, ends it (`keep`); the grid's own moves of the anchor do not
    /// (`anchorMoved`).
    private(set) var stoppedShortOf: AlbumGridAnchor?
    /// Whether the columns' width changed since a layout pass last settled the
    /// anchor (`settleWidth`): a pass that waits for the anchored album settles
    /// none. The person keeping another slot, or another list, ends it too.
    private(set) var widthUnsettled = false
    /// The scroll's offset, as the grid last set it or the person left it.
    var offset: CGFloat = 0

    /// Keeps `anchor` where it is on screen from now on, none for nil: the
    /// person chose it, or the grid goes to another list.
    mutating func keep(_ anchor: AlbumGridAnchor?) {
        self.anchor = anchor
        stoppedShortOf = nil
        widthUnsettled = false
    }

    /// The grid moves the anchor to `anchor` by itself, none for nil: its card
    /// has another place in the rows or has left the list, its row has loaded,
    /// the content's end stopped a change, or a change needs a slot to keep.
    mutating func anchorMoved(to anchor: AlbumGridAnchor?) {
        self.anchor = anchor
    }

    /// A layout pass settles the anchor. Returns whether the columns' width
    /// changed since one last did.
    mutating func settleWidth() -> Bool {
        defer { widthUnsettled = false }
        return widthUnsettled
    }

    /// The content's end stopped a change of the columns' width short of the
    /// anchor, with `top` on top.
    mutating func widthStopped(at top: AlbumGridAnchor?) {
        let short = anchor
        anchor = top
        stoppedShortOf = short
    }

    /// The columns' width changes: the anchor is the one that the last change
    /// of the width stopped short of, while the rows of `names` have a place
    /// for it. `placed` is core's answer for its card: nil before core
    /// answers, when the card stands where it stood, and an answer of nil
    /// when core places the card nowhere. The change is unsettled from here.
    mutating func widthChanges(
        in names: AlbumGridNames,
        placed: BridgeAlbumPlace??
    ) {
        // After `keep` below, which ends an unsettled change.
        defer { widthUnsettled = true }
        guard let short = stoppedShortOf else { return }
        let place: AlbumGridAnchor
        switch (short.shows, placed) {
        case (.album(let albumId, _, _), .some(let answer)):
            guard let answer else {
                albumGridAnchorLogger.info(
                    "Core places no card for the album the columns stopped short of, \(albumId); the grid does not go back to it"
                )
                stoppedShortOf = nil
                return
            }
            place = AlbumGridAnchor(
                shows: .album(
                    albumId: albumId,
                    position: Int(answer.position),
                    sectionId: answer.sectionId
                ),
                delta: short.delta
            )
        case (.album, nil), (.placeholder, _), (.detail, _):
            place = short
        }
        guard names.place(of: place.slot) != nil else {
            albumGridAnchorLogger.warning(
                "The rows hold no place for what the columns stopped short of, \(String(describing: place.shows)); the grid does not go back to it"
            )
            stoppedShortOf = nil
            return
        }
        keep(place)
    }
}
