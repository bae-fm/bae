import BaeKit
import CoreGraphics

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
    var anchor: AlbumGridAnchor? {
        didSet { if anchor != oldValue { stoppedShortOf = nil } }
    }
    /// The anchor that the content's end kept a change of the columns' width
    /// from reaching, while `anchor` is the slot on top where the scroll
    /// stopped. The next change of the width starts from it, so that a width
    /// that comes back shows the place the person left. Another anchor ends
    /// it.
    private(set) var stoppedShortOf: AlbumGridAnchor?
    /// The scroll's offset, as the grid last set it or the person left it.
    var offset: CGFloat = 0

    /// The content's end stopped a change of the columns' width short of the
    /// anchor, with `top` on top.
    mutating func widthStopped(at top: AlbumGridAnchor?) {
        let short = anchor
        anchor = top
        stoppedShortOf = short
    }

    /// The columns' width changes: the anchor is the one that the last change
    /// of the width stopped short of, when the rows of `names` still show its
    /// slot where it stood.
    mutating func widthChanges(in names: AlbumGridNames) {
        guard let short = stoppedShortOf else { return }
        if let place = names.place(of: short.slot),
            AlbumGridAnchorSlot(names.cell(place)) == short.shows
        {
            anchor = short
        }
        else {
            stoppedShortOf = nil
        }
    }
}
