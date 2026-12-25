import AppKit
import SwiftUI

/// The view the grid built for one slot: an album's tile or a placeholder,
/// which draw in AppKit, or the hosted SwiftUI view of a heading or the
/// detail.
enum AlbumGridBuiltSlot {
    case card(MacAlbumTile, albumId: String)
    case placeholder(AlbumGridPlaceholderView)
    case hosted(AlbumGridSlotView)

    var view: NSView {
        switch self {
        case .card(let card, _): card
        case .placeholder(let placeholder): placeholder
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

    /// Turns the controls of a detail's slot off while it closes, and on again
    /// when it comes back.
    @MainActor
    func setLeaving(_ leaving: Bool) {
        hosted?.detailHost?.departure.setLeaving(leaving)
    }

    /// Takes the slot out of the document. A hosted slot gives up its
    /// SwiftUI content first, while it is still in the window: content that
    /// left the window with its hosting view would update for the window it
    /// left, running the bodies and restarting the reads of views that are
    /// going.
    @MainActor
    func remove() {
        hosted?.setRoot(AnyView(EmptyView()))
        view.removeFromSuperview()
    }
}
