import BaeKit
import BaeKitServices

/// The details the grid shows, each under its card: the open album's, and the
/// drawn one while it is another album's, which closes as the new one opens.
/// With no album open the grid shows none.
@MainActor
struct AlbumGridDetails {
    let held: AlbumGridState
    /// The list the grid draws.
    let source: AlbumGridSource
    /// The open album's card as the person opened it.
    let openCard: BridgeAlbumCard?

    /// What the grid draws.
    enum Shown {
        /// The reads that place a detail answer from different states of the
        /// library: the grid keeps drawing what it drew, the detail `drawn`
        /// among it, and no other detail opens.
        case waits(drawn: AlbumGridState.PlacedDetail?)
        /// The open album's detail, once its page has answered and its card
        /// has a place, and the drawn detail while it is another album's than
        /// `open`'s. `places` has the place an anchor on a card with a detail
        /// takes, under each group the anchor may have the card in, so that
        /// the anchor and the detail move together.
        case draws(
            open: AlbumGridState.PlacedDetail?,
            closing: AlbumGridState.PlacedDetail?,
            places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)]
        )
    }

    /// The cards whose rows the list marks.
    var listCards: [BridgeAlbumCard] {
        var asked: [BridgeAlbumCard] = []
        if let openCard { asked.append(openCard) }
        if let drawn = held.drawnCard, drawn.albumId != openCard?.albumId {
            asked.append(drawn)
        }
        return asked
    }

    var shown: Shown {
        // The first input after the selection clears already draws no detail.
        // A layout pass can run before the grid's next input, and the close's
        // spring starts from that pass's rows.
        guard let openCard else {
            return .draws(open: nil, closing: nil, places: [])
        }
        var open: AlbumGridState.PlacedDetail?
        var closing: AlbumGridState.PlacedDetail?
        var places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)] = []
        var waits = false
        let drawn = held.placedDetail
        if held.readyPage != nil, let page = held.page(for: openCard.albumId) {
            switch place(of: openCard) {
            case .at(let position, let sectionId):
                // The detail that stands for this album keeps its slot's
                // name.
                let standing =
                    drawn?.card.albumId == openCard.albumId ? drawn : nil
                open = AlbumGridState.PlacedDetail(
                    card: AlbumGridOpenCard(
                        albumId: openCard.albumId,
                        position: position,
                        key: standing?.card.key
                    ),
                    page: page,
                    listing: AlbumGridState.Listing(
                        asked: openCard,
                        epoch: source.list.loadEpoch,
                        sectionId: sectionId
                    )
                )
                places += anchorPlaces(
                    openCard,
                    drawnIn: standing?.listing.sectionId,
                    at: position,
                    in: sectionId
                )
            case .wait:
                waits = true
            case .unplaced:
                break
            }
        }
        if let drawn, drawn.card.albumId != open?.card.albumId {
            switch place(of: drawn.listing.asked) {
            case .at(let position, let sectionId):
                closing = AlbumGridState.PlacedDetail(
                    card: AlbumGridOpenCard(
                        albumId: drawn.card.albumId,
                        position: position,
                        key: drawn.card.key
                    ),
                    page: drawn.page,
                    listing: drawn.listing
                )
                places += anchorPlaces(
                    drawn.listing.asked,
                    drawnIn: drawn.listing.sectionId,
                    at: position,
                    in: sectionId
                )
            case .wait:
                waits = true
            case .unplaced:
                break
            }
        }
        if waits {
            return .waits(drawn: drawn)
        }
        return .draws(open: open, closing: closing, places: places)
    }

    /// Core's place for the card opened as `asked`, under the drawn list's
    /// order.
    private func corePlace(of asked: BridgeAlbumCard) -> BridgeAlbumPlace?? {
        held.lists.openPlaces.place(source.placeRequest(of: asked))
    }

    /// The place at `position`, in the group `sectionId`, for an anchor on the
    /// card of `asked`'s album: the card in the group it was opened in, in
    /// `drawnIn`, where the grid drew its detail, or in `sectionId`.
    private func anchorPlaces(
        _ asked: BridgeAlbumCard,
        drawnIn: String?,
        at position: Int,
        in sectionId: String?
    ) -> [(card: BridgeAlbumCard, place: BridgeAlbumPlace)] {
        let place = BridgeAlbumPlace(
            position: UInt64(position),
            sectionId: sectionId
        )
        return [asked.sectionId, drawnIn, sectionId]
            .map {
                (
                    BridgeAlbumCard(albumId: asked.albumId, sectionId: $0),
                    place
                )
            }
    }

    private func place(of asked: BridgeAlbumCard) -> AlbumGridDetailPlace {
        let list = source.list
        let drawn = held.placedDetail
        return AlbumGridDetailPlace(
            marked: list.detailRow(of: asked),
            window: list.delivered,
            place: corePlace(of: asked),
            placeFailed: held.lists.openPlaces.failed(
                source.placeRequest(of: asked)
            ),
            underDrawnDetail: drawn?.card.albumId == asked.albumId,
            anotherOrder: drawn.map { $0.listing.epoch != list.loadEpoch }
                ?? false,
            listFailed: list.readFailed,
            grouping: source.grouping,
            totalCount: list.positionCount
        )
    }
}

extension AlbumGridDetails.Shown {
    /// The details the grid's next input has, the places an anchor on their
    /// cards takes, and whether the grid keeps what it drew instead. While it
    /// waits, the input has the drawn detail alone, as one that closes.
    struct Input {
        let open: AlbumGridState.PlacedDetail?
        let closing: AlbumGridState.PlacedDetail?
        let places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)]
        let waits: Bool
    }

    var input: Input {
        switch self {
        case .waits(let drawn):
            Input(open: nil, closing: drawn, places: [], waits: true)
        case .draws(let open, let closing, let places):
            Input(open: open, closing: closing, places: places, waits: false)
        }
    }
}
