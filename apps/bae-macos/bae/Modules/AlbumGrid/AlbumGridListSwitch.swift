import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// Draws the library's next list in the album grid once the grid can place
/// it: core has placed the kept card and the open album's card in it, and
/// the list's reads have answered at the kept card. Until then the grid
/// draws the list before it.
struct AlbumGridListSwitch: ViewModifier {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library

    let lists: AlbumGridLists
    /// The list the library shows.
    let source: AlbumGridSource
    /// The open album's card, while an album is open.
    let open: BridgeAlbumCard?
    /// The grid's viewport, whose slot on top the next list keeps.
    let viewport: AlbumGridViewport

    private var change: AlbumGridListChange? { lists.change(to: source) }

    private var opening: AlbumGridOpening? {
        change.flatMap { lists.opening(of: $0, open: open) }
    }

    func body(content: Content) -> some View {
        content
            .readOnAppear { lists.start(source) }
            .readTask(id: opening) {
                guard let change, let opening else { return }
                opening.screen.fit(change.next.list)
                await lists.open(change.next, at: opening)
                guard !Task.isCancelled else { return }
                lists.draw(change, in: viewport)
            }
            .readTask(id: placeRequest(of: lists.kept)) {
                await follow(lists.kept, in: lists.keptPlaces)
            }
            .readTask(id: placeRequest(of: open)) {
                await follow(open, in: lists.openPlaces)
            }
    }

    private func placeRequest(of card: BridgeAlbumCard?) -> AlbumPlaceRequest? {
        guard let change, let card else { return nil }
        return change.next.placeRequest(of: card)
    }

    /// Follows where core places `card` in the next list. When core cannot
    /// say, the grid draws the next list without keeping the card.
    private func follow(_ card: BridgeAlbumCard?, in places: AlbumGridPlaces)
        async
    {
        guard let change, let request = placeRequest(of: card) else {
            return
        }
        await places.follow(request, in: library) { error in
            uiStore.showError(error)
            lists.draw(change, in: viewport)
        }
    }
}
