import AppKit

/// The view the grid built for one slot: an album's tile, which draws in
/// AppKit, or the hosted SwiftUI view of a heading, a filler or the detail.
/// A placeholder gets no view: it draws nothing.
enum AlbumGridBuiltSlot {
    case card(MacAlbumTile, albumId: String)
    case hosted(AlbumGridSlotView)

    var view: NSView {
        switch self {
        case .card(let card, _): card
        case .hosted(let hosted): hosted
        }
    }

    var card: MacAlbumTile? {
        guard case .card(let card, _) = self else { return nil }
        return card
    }

    var hosted: AlbumGridSlotView? {
        guard case .hosted(let hosted) = self else { return nil }
        return hosted
    }
}
