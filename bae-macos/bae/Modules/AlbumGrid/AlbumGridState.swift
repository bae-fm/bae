import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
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
public final class AlbumGridState {
    public init() {}

    /// Where the grid's scroll stands, and the slot it keeps on top.
    @ObservationIgnored
    let viewport = AlbumGridViewport()
    /// The list the grid draws, and where core places the kept and open
    /// cards.
    @ObservationIgnored
    let lists = AlbumGridLists()
    /// The shape of the list the grid draws, at its column count.
    @ObservationIgnored
    let shapes = AlbumGridShapes()
    /// The card the person opened or a reveal scrolled to. An album grouped
    /// by artist has a card in each of its artists' groups, and its detail
    /// opens under the one opened; an album selected elsewhere opens under
    /// its first card.
    var openedCard: AlbumGridCard?
    /// The card whose detail stands as the rows have it: the open album's
    /// once its detail has what it shows, and while the person has opened
    /// another album, the album open before it, whose detail closes as the
    /// new one opens. Nil when no detail stands.
    @ObservationIgnored
    private(set) var detailCard: AlbumGridOpenCard?
    /// How many times a detail has opened where none stood: each open's
    /// detail slot is a new view that measures itself and reports its height,
    /// also when a detail that is still closing is opened again.
    private(set) var openCount = 0

    /// The reads of the detail in the grid's rows.
    @ObservationIgnored
    private var shownPage: Page?
    /// The reads of a new detail, from the request until the page answers.
    @ObservationIgnored
    private var openingPage: Page?
    /// The new detail can enter the grid once its page has answered.
    private var readyPage: Page?

    struct Page {
        let request: BridgeAlbumDetailRequest
        let reader: AlbumPageReader
        var albumId: String { request.albumId }
    }

    /// Starts the detail's live reads before the grid builds its view.
    func readPage(_ request: BridgeAlbumDetailRequest, in library: Library) {
        if let openingPage, request.albumId == openingPage.albumId {
            self.openingPage = Page(
                request: request,
                reader: openingPage.reader
            )
            openingPage.reader.show(request)
            return
        }
        if let shownPage, request.albumId == shownPage.albumId {
            openingPage = nil
            if readyPage?.reader !== shownPage.reader { readyPage = shownPage }
            shownPage.reader.show(request)
            return
        }
        if request == readyPage?.request {
            openingPage = nil
            return
        }
        if readyPage?.reader !== shownPage?.reader { readyPage = shownPage }
        let reader = AlbumPageReader(library: library) { [weak self] reader in
            guard let self, let page = self.openingPage, page.reader === reader
            else { return }
            self.openingPage = nil
            self.readyPage = page
        }
        openingPage = Page(request: request, reader: reader)
        reader.show(request)
    }

    /// The requested or still visible detail's reader.
    func pageReader(for albumId: String) -> AlbumPageReader? {
        page(for: albumId)?.reader
    }

    private func page(for albumId: String) -> Page? {
        if readyPage?.albumId == albumId { return readyPage }
        if shownPage?.albumId == albumId { return shownPage }
        return nil
    }

    /// Captures the readers that the slots of one grid input can draw.
    func pages(for cards: [AlbumGridOpenCard]) -> [String: Page] {
        var pages: [String: Page] = [:]
        for card in cards {
            pages[card.albumId] = page(for: card.albumId)
        }
        return pages
    }

    /// Records the card and reader the grid placed in its detail row.
    func placeDetail(_ card: AlbumGridOpenCard, page: Page?) {
        shownPage = page
        detailCard = card
    }

    /// Closes the detail and ends its reads.
    public func closeDetail() {
        openingPage = nil
        readyPage = nil
        shownPage = nil
        detailCard = nil
        viewport.heights.details = [:]
    }

    /// A detail opened where none stood.
    func openedDetail() {
        openCount += 1
    }
}

/// Follows requests from the rest of the app and changes of release within
/// the selected album, including changes while its first answers are pending.
struct AlbumGridPageChoice: ViewModifier {
    @Environment(UiStore.self)
    private var uiStore

    let read: (BridgeAlbumDetailRequest) -> Void

    func body(content: Content) -> some View {
        content.readOnChange(
            of: uiStore.selectedAlbumId.map(uiStore.albumPageRequest(for:)),
            initial: true
        ) { _, request in
            if let request { read(request) }
        }
    }
}

extension UiStore {
    func albumPageRequest(for albumId: String) -> BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: albumId,
            chosenReleaseId: selectedReleaseIdByAlbum[albumId],
            trackId: nil
        )
    }
}
