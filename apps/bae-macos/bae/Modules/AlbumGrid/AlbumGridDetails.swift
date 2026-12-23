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
    struct Shown {
        /// The open album's detail, once its page has answered and its card
        /// has a place.
        var open: AlbumGridState.PlacedDetail?
        /// The drawn detail, while it is another album's than `open`'s.
        var closing: AlbumGridState.PlacedDetail?
        /// The place an anchor on a card with a detail takes, under each
        /// group the anchor may have the card in, so that the anchor and the
        /// detail move together.
        var places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)] = []
        /// Whether the grid keeps drawing what it drew: the reads that place
        /// a detail answer from different states of the library.
        var waits = false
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
        var shown = Shown()
        // The first input after the selection clears already draws no detail.
        // A layout pass can run before the grid's next input, and the close's
        // spring starts from that pass's rows.
        guard let openCard else { return shown }
        let drawn = held.placedDetail
        if held.readyPage != nil, let page = held.page(for: openCard.albumId) {
            switch place(of: openCard) {
            case .at(let position):
                // The detail that stands for this album keeps its slot's
                // name.
                let standing =
                    drawn?.card.albumId == openCard.albumId ? drawn : nil
                let sectionId = sectionId(at: position)
                shown.open = AlbumGridState.PlacedDetail(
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
                shown.places += anchorPlaces(
                    openCard,
                    drawnIn: standing?.listing.sectionId,
                    at: position,
                    in: sectionId
                )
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
                shown.places += anchorPlaces(
                    drawn.listing.asked,
                    drawnIn: drawn.listing.sectionId,
                    at: position,
                    in: sectionId(at: position)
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
    private func corePlace(of asked: BridgeAlbumCard) -> BridgeAlbumPlace?? {
        held.lists.openPlaces.place(source.placeRequest(of: asked))
    }

    /// The artist's group that the rows about to be drawn put `position` in;
    /// nil in a flat grid.
    private func sectionId(at position: Int) -> String? {
        guard source.groupByArtist else { return nil }
        return BridgeLibraryBrowseSection.containing(
            UInt64(position),
            in: source.list.sections
        )?
        .id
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
            positions: source.groupByArtist
                ? list.sections.last.map {
                    Int($0.firstPosition + $0.albumCount)
                } ?? 0
                : list.positionCount
        )
    }
}
