import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// Draws the library's next list in the album grid once the grid can place
/// it: core has placed the kept card and the open album's card in it, the
/// list's reads have answered at the kept card, the list places the open
/// album's detail, and the crate carries the anchor into its rows. Until then
/// the grid draws the list before it.
struct AlbumGridListSwitch: ViewModifier {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library
    @Environment(\.commandCount)
    private var commandCount

    /// What the grid keeps, whose slot on top the next list keeps.
    let held: AlbumGridState
    /// The album browse slot, which says what list the library shows.
    let albums: BrowseListSlot<AlbumList, BridgeSortCriterion>
    /// The list the grid draws first.
    let first: AlbumGridSource
    /// The open album's card, while an album is open.
    let open: BridgeAlbumCard?
    /// Where the next list's reads have answered.
    @State
    private var opened: AlbumGridOpening?

    private var lists: AlbumGridLists { held.lists }
    private var viewport: AlbumGridViewport { held.viewport }
    private var change: AlbumGridListChange? {
        albums.shown.flatMap(lists.change(to:))
    }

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
        return lists.carried(change, open: open, in: held)
    }

    private func draw() {
        guard let change else { return }
        lists.draw(change, open: open, in: held)
    }

    func body(content: Content) -> some View {
        content
            .readOnAppear { lists.start(first) }
            .readTask(id: opening) {
                guard let change, let opening else { return }
                // Counted until `opened` is set, so that the app has not
                // settled between the reads' answers and the next list's draw.
                await UnansweredCommand.run(counting: commandCount) {
                    // `run` suspends before this starts, so a newer opening can
                    // have replaced this one.
                    guard !Task.isCancelled else { return }
                    opening.screen.fit(change.next.list)
                    await lists.open(change.next, at: opening)
                    guard !Task.isCancelled else { return }
                    opened = opening
                }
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
