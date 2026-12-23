import BaeKit
import BaeKitServices

/// The details the grid shows, each under its card: the open album's, and the
/// drawn one while it is another album's, which closes as the new one opens.
@MainActor
struct AlbumGridDetails {
    let held: AlbumGridState
    /// The list the grid draws.
    let source: AlbumGridSource
    /// The open album's card as the person opened it.
    let openCard: AlbumGridCard?

    /// What the grid draws.
    struct Shown {
        /// The open album's detail, once its page has answered and its card
        /// has a place.
        var open: AlbumGridState.PlacedDetail?
        /// The drawn detail, while it is another album's than `open`'s.
        var closing: AlbumGridState.PlacedDetail?
        /// The place of each card with a detail, which an anchor on that card
        /// takes, so that the anchor and the detail move together.
        var places: [(card: AlbumGridCard, place: BridgeAlbumPlace)] = []
        /// Whether the grid keeps drawing what it drew: the reads that place
        /// a detail answer from different states of the library.
        var waits = false
    }

    /// The cards whose rows the list marks.
    var listCards: [BridgeAlbumCard] {
        var asked: [AlbumGridCard] = []
        if let openCard { asked.append(openCard) }
        if let drawn = held.drawnCard, drawn.albumId != openCard?.albumId {
            asked.append(drawn)
        }
        return asked.map(listCard).filter(source.marks)
    }

    var shown: Shown {
        var shown = Shown()
        let drawn = held.placedDetail
        if let openCard, held.readyPage != nil,
            let page = held.page(for: openCard.albumId)
        {
            switch place(of: openCard) {
            case .at(let position):
                // The detail that stands for this album keeps its slot's
                // name.
                shown.open = AlbumGridState.PlacedDetail(
                    card: AlbumGridOpenCard(
                        albumId: openCard.albumId,
                        position: position,
                        key: drawn?.card.albumId == openCard.albumId
                            ? drawn?.card.key : nil
                    ),
                    page: page,
                    listing: AlbumGridState.Listing(
                        asked: openCard,
                        epoch: source.list.loadEpoch
                    )
                )
                shown.places.append(anchorPlace(openCard, at: position))
            case .wait:
                shown.waits = true
            case .unplaced:
                break
            }
        }
        if let drawn, drawn.card.albumId != shown.open?.card.albumId {
            switch place(of: drawn.listing.asked) {
            case .at(let position):
                shown.closing = AlbumGridState.PlacedDetail(
                    card: AlbumGridOpenCard(
                        albumId: drawn.card.albumId,
                        position: position,
                        key: drawn.card.key
                    ),
                    page: drawn.page,
                    listing: drawn.listing
                )
                shown.places.append(
                    anchorPlace(drawn.listing.asked, at: position)
                )
            case .wait:
                shown.waits = true
            case .unplaced:
                break
            }
        }
        if shown.waits {
            // The drawn detail keeps its position, and no other opens.
            return Shown(open: nil, closing: drawn, waits: true)
        }
        return shown
    }

    /// Core's place for the card opened as `asked`, under the drawn list's
    /// order.
    private func corePlace(of asked: AlbumGridCard) -> BridgeAlbumPlace?? {
        held.lists.openPlaces.place(source.placeRequest(of: asked))
    }

    /// The card the list marks for `asked`: in the grouped grid, in the group
    /// core places it in, or until core answers, the one it was opened in.
    private func listCard(_ asked: AlbumGridCard) -> BridgeAlbumCard {
        source.listCard(
            albumId: asked.albumId,
            // Only a grouped grid's card has a section, so the flat grid asks
            // core nothing here.
            sectionId: source.groupByArtist
                ? corePlace(of: asked).flatMap { $0?.sectionId }
                    ?? asked.sectionId
                : nil
        )
    }

    private func anchorPlace(_ asked: AlbumGridCard, at position: Int)
        -> (card: AlbumGridCard, place: BridgeAlbumPlace)
    {
        let sectionId = listCard(asked).sectionId
        return (
            AlbumGridCard(albumId: asked.albumId, sectionId: sectionId),
            BridgeAlbumPlace(
                position: UInt64(position),
                sectionId: sectionId
            )
        )
    }

    private func place(of asked: AlbumGridCard) -> AlbumGridDetailPlace {
        let list = source.list
        let drawn = held.placedDetail
        return AlbumGridDetailPlace(
            of: listCard(asked),
            window: list.delivered,
            place: corePlace(of: asked),
            placeFailed: held.lists.openPlaces.failed(
                source.placeRequest(of: asked)
            ),
            underDrawnDetail: drawn?.card.albumId == asked.albumId,
            anotherOrder: drawn.map { $0.listing.epoch != list.loadEpoch }
                ?? false,
            listFailed: list.readFailed,
            positions: source.groupByArtist
                ? list.sections.last.map {
                    Int($0.firstPosition + $0.albumCount)
                } ?? 0
                : list.positionCount
        )
    }
}
