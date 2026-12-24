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
    /// come or go above it. `takesTopSlot` names an album at its place in a
    /// new list, where the album can stand anywhere in its row: the next keep
    /// moves the anchor to the first slot of the row on top.
    case album(
        albumId: String,
        position: Int,
        sectionId: String?,
        takesTopSlot: Bool = false
    )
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

    /// Whether the next keep moves the anchor to the first slot of its row.
    var takesTopSlot: Bool {
        if case .album(_, _, _, true) = self { return true }
        return false
    }

    /// This slot once its row's first slot is the anchor.
    var settled: AlbumGridAnchorSlot {
        guard case .album(let albumId, let position, let sectionId, _) = self
        else { return self }
        return .album(
            albumId: albumId,
            position: position,
            sectionId: sectionId
        )
    }

    var slot: AlbumGridSlot {
        switch self {
        case .album(_, let position, let sectionId, _),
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
    var anchor: AlbumGridAnchor?
    /// The scroll's offset, as the grid last set it or the person left it.
    var offset: CGFloat = 0
}
