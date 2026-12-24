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

    /// One card's detail in the rows the grid is about to draw.
    private enum Placement {
        /// The detail under its card, with the places an anchor on the card
        /// takes.
        case placed(
            AlbumGridState.PlacedDetail,
            places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)]
        )
        /// A newer answer is on its way.
        case waits
        /// The grid draws no detail for the card.
        case unplaced

        var detail: AlbumGridState.PlacedDetail? {
            guard case .placed(let detail, _) = self else { return nil }
            return detail
        }

        var places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)] {
            guard case .placed(_, let places) = self else { return [] }
            return places
        }

        var waits: Bool {
            guard case .waits = self else { return false }
            return true
        }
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
        let drawn = held.placedDetail
        var open = Placement.unplaced
        if held.readyPage != nil, let page = held.page(for: openCard.albumId) {
            // The detail that stands for this album keeps its slot's name.
            let standing =
                drawn?.card.albumId == openCard.albumId ? drawn : nil
            open = placement(
                of: openCard,
                drawnIn: standing?.listing.sectionId,
                key: standing?.card.key,
                page: page
            ) { sectionId in
                AlbumGridState.Listing(
                    asked: openCard,
                    epoch: source.list.loadEpoch,
                    sectionId: sectionId
                )
            }
        }
        var closing = Placement.unplaced
        if let drawn, drawn.card.albumId != open.detail?.card.albumId {
            closing = placement(
                of: drawn.listing.asked,
                drawnIn: drawn.listing.sectionId,
                key: drawn.card.key,
                page: drawn.page
            ) { _ in drawn.listing }
        }
        if open.waits || closing.waits {
            return .waits(drawn: drawn)
        }
        return .draws(
            open: open.detail,
            closing: closing.detail,
            places: open.places + closing.places
        )
    }

    /// The detail of the card opened as `asked`, showing `page` in the slot
    /// `key` names, where the drawn list's rows have the card. `drawnIn` is
    /// the group the grid drew the detail in, and `listing` what the detail
    /// stands in once it is in the group `sectionId`.
    private func placement(
        of asked: BridgeAlbumCard,
        drawnIn: String?,
        key: String?,
        page: AlbumGridState.Page,
        listing: (_ sectionId: String?) -> AlbumGridState.Listing
    ) -> Placement {
        switch place(of: asked) {
        case .at(let found):
            let position = Int(found)
            let sectionId = sectionId(ofPosition: position)
            return .placed(
                AlbumGridState.PlacedDetail(
                    card: AlbumGridOpenCard(
                        albumId: asked.albumId,
                        position: position,
                        key: key
                    ),
                    page: page,
                    listing: listing(sectionId)
                ),
                places: anchorPlaces(
                    asked,
                    drawnIn: drawnIn,
                    at: position,
                    in: sectionId
                )
            )
        case .wait:
            return .waits
        case .unplaced:
            return .unplaced
        }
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

    /// Where the rows about to be drawn have the detail of the card opened as
    /// `asked`.
    private func place(
        of asked: BridgeAlbumCard
    ) -> BridgeAlbumGridDetailPlace {
        let list = source.list
        let drawn = held.placedDetail
        let window = windowMark(of: asked)
        return bridgeAlbumGridDetailPlace(
            card: BridgeAlbumGridDetailCard(
                place: placed(asked, windowHasRow: window?.row != nil),
                window: window,
                hasDrawnDetail: drawn?.card.albumId == asked.albumId
            ),
            anotherOrder: drawn.map { $0.listing.epoch != list.loadEpoch }
                ?? false,
            positions: positions,
            listFailed: list.readFailed
        )
    }

    /// What the list's last answer says of the card, none when it doesn't
    /// name the card.
    private func windowMark(
        of asked: BridgeAlbumCard
    ) -> BridgeAlbumGridWindowMark? {
        guard let window = source.list.delivered,
            let marked = source.list.detailRow(of: asked)
        else { return nil }
        return BridgeAlbumGridWindowMark(
            start: UInt64(window.start),
            rowCount: UInt64(window.rows.count),
            row: marked.row
        )
    }

    /// What core says of where the card stands. The place matters only while
    /// the window has no row for the card, and the grid reads it only then,
    /// so that a view whose detail the window places draws nothing again as
    /// the place arrives.
    private func placed(
        _ asked: BridgeAlbumCard,
        windowHasRow: Bool
    ) -> BridgeAlbumGridPlaced {
        if held.lists.openPlaces.failed(source.placeRequest(of: asked)) {
            return .unread
        }
        if windowHasRow { return .unanswered }
        return switch corePlace(of: asked) {
        case nil: .unanswered
        case .some(nil): .gone
        case .some(let found?): .at(found.position)
        }
    }

    /// What says how many positions the rows about to be drawn have.
    private var positions: BridgeAlbumGridPositions {
        switch source.grouping {
        case .flat:
            .flat(count: UInt64(source.list.positionCount))
        case .byArtist(let sections):
            sections.last.map {
                .byArtist(
                    lastFirstPosition: $0.firstPosition,
                    lastAlbumCount: $0.albumCount
                )
            } ?? .byArtistBeforeGroups
        }
    }

    /// The group of the rows about to be drawn that has `position`, which
    /// they have; none in the flat grid.
    private func sectionId(ofPosition position: Int) -> String? {
        guard case .byArtist(let sections) = source.grouping else { return nil }
        // The grid places the detail before it has measured its columns, so
        // core finds the section from the groups, with no list of rows.
        guard
            let group = bridgeAlbumGridSectionOf(
                position: UInt64(position),
                groups: sections.map {
                    BridgeAlbumGridGroupPositions(
                        firstPosition: $0.firstPosition,
                        albumCount: $0.albumCount
                    )
                }
            )
        else {
            preconditionFailure(
                "no artist's group has position \(position), which is before the last group's end"
            )
        }
        return sections[Int(group)].id
    }
}

extension AlbumGridDetails.Shown {
    /// The open album's detail that the grid draws; none while it waits.
    var open: AlbumGridState.PlacedDetail? {
        guard case .draws(let open, _, _) = self else { return nil }
        return open
    }

    /// The detail drawn before that the grid draws apart from `open`: the one
    /// that closes, or, while the grid waits, the drawn one alone.
    var drawn: AlbumGridState.PlacedDetail? {
        switch self {
        case .waits(let drawn): drawn
        case .draws(_, let closing, _): closing
        }
    }

    /// The places an anchor on a card with a detail takes; none while the
    /// grid waits.
    var places: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)] {
        guard case .draws(_, _, let places) = self else { return [] }
        return places
    }
}
