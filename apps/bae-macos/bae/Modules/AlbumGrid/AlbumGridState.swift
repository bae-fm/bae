import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import Observation
import SwiftUI
import os.log

private let albumGridStateLogger = Logger.bae("AlbumGridState")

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

    /// The list the grid draws, none before it first draws one. While the
    /// list of the person's last choice of order or grouping isn't drawn yet,
    /// this is the one before it.
    public var drawnList: AlbumGridSource? { lists.drawn }

    /// Where the grid's scroll stands, and the slot it keeps on top.
    @ObservationIgnored
    let viewport = AlbumGridViewport()
    /// The list the grid draws, and where core places the kept and open
    /// cards.
    @ObservationIgnored
    let lists = AlbumGridLists()
    /// The list the grid draws, as its rows arrange it at its column count.
    @ObservationIgnored
    let models = AlbumGridModels()
    /// The card the person opened or a reveal scrolled to. An album grouped
    /// by artist has a card in each of its artists' groups, and its detail
    /// opens under the one opened; an album selected elsewhere opens under
    /// its first card.
    var openedCard: BridgeAlbumCard?
    /// The detail whose card and page the grid last placed. A browsing
    /// session keeps a placed detail open through a switch of sections.
    @ObservationIgnored
    private(set) var placedDetail: PlacedDetail?
    /// The card `placedDetail` was opened as, which the grid follows the
    /// place of and has the list mark for as long as it draws the detail.
    private(set) var drawnCard: BridgeAlbumCard?
    /// How many times a detail has opened where none stood: each open's
    /// detail slot is a new view that measures itself and reports its height,
    /// also when a detail that is still closing is opened again.
    private(set) var openCount = 0

    /// The reads of a new detail, from its request until the page answers.
    @ObservationIgnored
    private var opening: Page?
    /// The new detail can enter the grid once its page has answered.
    private(set) var readyPage: Page?

    struct Page {
        let request: BridgeAlbumDetailRequest
        let reader: AlbumPageReader
        var albumId: String { request.albumId }
    }

    struct PlacedDetail {
        let card: AlbumGridOpenCard
        let page: Page
        let listing: Listing
    }

    /// What a placed detail stands in: the card it was opened as, the list
    /// whose rows it is among, and the artist's group of those rows it is in,
    /// nil in a flat grid. A write can put the album in another group than the
    /// card was opened in.
    struct Listing: Equatable {
        let asked: BridgeAlbumCard
        let epoch: LoadEpoch
        let sectionId: String?
    }

    /// Starts the detail's live reads before the grid builds its view.
    func readPage(
        _ request: BridgeAlbumDetailRequest,
        in library: Library,
        onMissing: @escaping (String) -> Void
    ) {
        if let page = opening, request.albumId == page.albumId {
            opening = Page(request: request, reader: page.reader)
            page.reader.show(request)
            return
        }
        if let shownPage = placedDetail?.page,
            request.albumId == shownPage.albumId
        {
            cancelUnplacedDetail()
            shownPage.reader.show(request)
            return
        }
        if request == readyPage?.request {
            cancelOpening()
            return
        }
        cancelUnplacedDetail()
        let reader = AlbumPageReader(
            library: library,
            onFirstAnswer: { [weak self] answered, reader in
                guard let self, let opening = self.opening,
                    opening.request == answered
                else { return }
                if let reader {
                    self.opening = nil
                    self.readyPage = Page(request: answered, reader: reader)
                }
                else {
                    self.cancelOpening()
                    albumGridStateLogger.info(
                        "The read found no page for album \(answered.albumId)"
                    )
                    onMissing(answered.albumId)
                }
            },
            onMissing: onMissing
        )
        opening = Page(request: request, reader: reader)
        reader.show(request)
    }

    private func cancelOpening() {
        opening?.reader.close()
        opening = nil
    }

    /// The answered read the grid can draw for the given album.
    func page(for albumId: String) -> Page? {
        if readyPage?.albumId == albumId { return readyPage }
        if let placedDetail, placedDetail.card.albumId == albumId {
            return placedDetail.page
        }
        return nil
    }

    /// Records the card and reader the grid placed in its detail row.
    func placeDetail(
        _ card: AlbumGridOpenCard,
        page: Page,
        listing: Listing
    ) {
        if let previous = placedDetail?.page.reader, previous !== page.reader {
            previous.close()
        }
        placedDetail = PlacedDetail(card: card, page: page, listing: listing)
        if drawnCard != listing.asked { drawnCard = listing.asked }
    }

    /// Stops opening a detail that the grid never placed.
    private func cancelUnplacedDetail() {
        cancelOpening()
        let placed = placedDetail?.page
        if readyPage?.reader !== placed?.reader {
            readyPage?.reader.close()
            readyPage = placed
        }
    }

    /// Ends subscriptions when the grid goes out of view. The same reader
    /// draws the returning detail while it resumes its subscriptions.
    func leaveGrid() {
        cancelUnplacedDetail()
        placedDetail?.page.reader.suspend()
    }

    /// Closes the detail and ends its reads.
    public func closeDetail() {
        cancelUnplacedDetail()
        placedDetail?.page.reader.close()
        readyPage = nil
        placedDetail = nil
        drawnCard = nil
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
        let request = uiStore.selectedAlbumId.map(
            uiStore.albumPageRequest(for:)
        )
        content.readTask(id: request, reads: request != nil) {
            if let request, !Task.isCancelled { read(request) }
        }
    }
}

extension UiStore {
    func albumPageRequest(for albumId: String) -> BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: albumId,
            chosenReleaseId: selectedReleaseIdByAlbum[albumId],
            trackId: navigatedTrackIdByAlbum[albumId]
        )
    }
}
