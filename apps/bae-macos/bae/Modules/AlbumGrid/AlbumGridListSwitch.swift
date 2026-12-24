import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// Draws the library's next list in the album grid once the grid can place
/// it: core has placed the kept card and the open album's card in it, the
/// list's reads have answered at the kept card, and the crate carries the
/// anchor into its rows. Until then the grid draws the list before it.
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
    /// The model of the next list's rows.
    let models: AlbumGridModels
    /// Where the next list's reads have answered.
    @State
    private var opened: AlbumGridOpening?

    private var change: AlbumGridListChange? { lists.change(to: source) }

    /// The card the next list keeps on top: the one the grid keeps, and
    /// before there is one, the one on top. A grid at its top keeps none.
    private var kept: BridgeAlbumCard? {
        // Read first, so that the body follows it also at the top.
        let followed = lists.kept
        return viewport.isAtTop
            ? nil : followed ?? viewport.held?.shows.card
    }

    private var opening: AlbumGridOpening? {
        change.flatMap {
            lists.opening(
                of: $0,
                keeping: kept,
                open: open,
                atTop: viewport.isAtTop
            )
        }
    }

    /// Where the anchor goes in the next list, once its reads have answered
    /// where it opens.
    private var carried: AlbumGridListCarry? {
        guard let change, let opening, opening == opened else { return nil }
        return lists.carried(
            change,
            open: open,
            in: viewport,
            models: models
        )
    }

    private func draw() {
        guard let change else { return }
        lists.draw(change, open: open, in: viewport, models: models)
    }

    func body(content: Content) -> some View {
        content
            .readOnAppear { lists.start(source) }
            .readTask(id: opening) {
                guard let change, let opening else { return }
                opening.screen.fit(change.next.list)
                await lists.open(change.next, at: opening)
                guard !Task.isCancelled else { return }
                opened = opening
            }
            .readTask(id: carried, reads: carried != nil) {
                if carried != nil { draw() }
            }
            .readTask(id: placeRequest(of: kept)) {
                await follow(kept, in: lists.keptPlaces)
            }
            .readTask(id: placeRequest(of: open)) {
                await follow(open, in: lists.openPlaces)
            }
    }

    private func placeRequest(of card: BridgeAlbumCard?) -> AlbumPlaceRequest? {
        guard let change, let card else { return nil }
        return change.next.placeRequest(of: card)
    }

    /// Follows where core places `card` in the next list, and shows why when
    /// core cannot say.
    private func follow(_ card: BridgeAlbumCard?, in places: AlbumGridPlaces)
        async
    {
        guard let request = placeRequest(of: card) else { return }
        await places.follow(request, in: library) { error in
            uiStore.showError(error)
        }
    }
}
