import Observation
import SwiftUI

/// What the album grid keeps while the library is out of view: the scroll
/// and the slot it keeps on top, the height of the open detail, where core
/// placed the open and kept cards, the card the person opened and the width
/// the columns stand in. The library session owns it, so the grid that is
/// built again when the library comes back from another section starts from
/// what it left, and its first frame shows the rows as they were.
@MainActor
@Observable
final class AlbumGridState {
    /// Where the grid's scroll stands, and the slot it keeps on top.
    @ObservationIgnored
    let viewport = AlbumGridViewport()
    /// The list the grid draws, and where core places the kept and open
    /// cards.
    @ObservationIgnored
    let lists = AlbumGridLists()
    /// The card the person opened or a reveal scrolled to. An album grouped
    /// by artist has a card in each of its artists' groups, and its detail
    /// opens under the one opened; an album selected elsewhere opens under
    /// its first card.
    var openedCard: AlbumGridCard?
    /// The card whose detail stands as the rows have it: the open album's
    /// once its detail has what it shows, and while the person has opened
    /// another album, the album open before it, whose detail closes as the
    /// new one opens. Nil when no detail stands.
    var detailCard: AlbumGridOpenCard?
    /// The width the columns are laid out for: the main window's content's
    /// width once the side pane comes to rest, so that the cards move to
    /// their final columns on the pane's spring. Nil outside the main
    /// window, where the grid's own width gives the columns.
    var columnsWidth: CGFloat?
    /// How many times a detail has opened where none stood: each open's
    /// detail slot is a new view that measures itself and reports its height,
    /// also when a detail that is still closing is opened again.
    private(set) var openCount = 0

    /// A detail opened where none stood.
    func openedDetail() {
        openCount += 1
    }

    /// The detail of `card`'s album, when one stands, stands under `card`'s
    /// position, with the key it had.
    func moveDetailCard(to card: AlbumGridOpenCard) {
        guard let held = detailCard, held.albumId == card.albumId else {
            return
        }
        detailCard = AlbumGridOpenCard(
            albumId: card.albumId,
            position: card.position,
            key: held.key
        )
    }

    #if DEBUG
        /// Puts the grid where an app's grid starts when its rows arrive after
        /// its first layout: at the content's start, keeping no card.
        func startOverForTesting() {
            lists.keep(nil)
            viewport.resetScrollForTesting()
        }

        /// The album whose detail stood when the grid last came to rest,
        /// which says what a UI test's next event announces.
        var restedAlbum: String?
    #endif
}
