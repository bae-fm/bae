import BaeKit
import BaeKitServices
import MacServices
import OSLog
import Observation
import SwiftUI

private let albumGridListsLogger = Logger.bae("AlbumGridLists")

/// A list the album grid can draw, with the order it reads its albums in:
/// the album browse slot's list as the slot shows it.
public typealias AlbumGridSource = BrowseListSlot<
    AlbumList, BridgeSortCriterion
>
    .Shown

@MainActor
extension AlbumGridSource {
    /// Whether the list reads its albums by artist: whether it reads the
    /// artists' headings.
    var groupByArtist: Bool { list.readsHeadings }

    /// How the grid groups the list's cards.
    var grouping: AlbumGridGrouping {
        groupByArtist
            ? .byArtist(list.sections)
            : .flat(everyCardShowsArtistLine: list.everyCardShowsArtistLine)
    }

    /// What the grid asks core to place: `card`'s album under this list's
    /// order, in the card's artist's group when the list groups by artist,
    /// else the album's first card.
    func placeRequest(of card: BridgeAlbumCard) -> AlbumPlaceRequest {
        AlbumPlaceRequest(
            albumId: card.albumId,
            sectionId: groupByArtist ? card.sectionId : nil,
            sortCriteria: sortCriteria,
            groupByArtist: groupByArtist
        )
    }
}

/// The library's next list, while the grid draws the list before it.
struct AlbumGridListChange {
    let drawn: AlbumGridSource
    let next: AlbumGridSource
}

/// What the grid does with the rows its drawn list has now.
enum AlbumGridRowsAnswer: Equatable {
    case draws
    /// The grid keeps what it drew. `loading` is where core places the kept
    /// card, when the list has no row there yet.
    case waits(loading: Int?)

    /// The row of `list`, the drawn list, to load before the grid can draw.
    @MainActor
    func keptRow(in list: AlbumList) -> AlbumGridKeptRow? {
        guard case .waits(loading: let position?) = self else { return nil }
        return AlbumGridKeptRow(epoch: list.loadEpoch, position: position)
    }
}

/// A row of a list that core places the kept card in.
struct AlbumGridKeptRow: Equatable {
    // periphery:ignore - compared, never read: a list that replaces the drawn
    // one loads the row again.
    let epoch: LoadEpoch
    let position: Int

    /// Keeps the row loaded until the calling task is cancelled.
    @MainActor
    func load(in list: AlbumList) async {
        await list.withPage(containing: position) {
            await Task.untilCancelled()
        }
    }
}

/// Where the anchor goes into the next list's rows, with the names at the
/// places of those rows when the anchor takes another one.
private struct AlbumGridListCarry {
    let carry: BridgeAlbumGridCarry
    var names: AlbumGridNames?
}

/// Where a list that replaces the drawn one opens: at the position of the
/// card the grid keeps on top, or else of the open album's card, or else of
/// the drawn list's first row on screen.
struct AlbumGridOpening: Equatable {
    // periphery:ignore - part of what makes two openings equal: compared, never read.
    let epoch: LoadEpoch
    let position: Int
    /// The screen the next list's window is sized to.
    let screen: AlbumGridScreen
    /// The open album's card, which the next list marks from its first rows.
    let detailCard: BridgeAlbumCard?
}

/// The list the album grid draws, and where core places the card it keeps
/// on top and the open album's card, in that list and in the list that
/// replaces it.
///
/// The grid keeps drawing a list until it can draw the library's next one
/// with the kept card where it stands on screen: core has placed the kept
/// and open cards in the new list, or could not, the new list's reads have
/// answered at the kept card, and its row there has the kept card. Then it
/// draws the new list in one step.
@MainActor
@Observable
final class AlbumGridLists {
    /// The list the grid draws; nil until the grid first shows one.
    private(set) var drawn: AlbumGridSource?
    /// The card the grid keeps on top, while it keeps one.
    private(set) var kept: BridgeAlbumCard?
    /// The screen the grid's last layout pass measured; nil before its first.
    private(set) var screen: AlbumGridScreen?
    /// Where core places the open album's card, under the drawn list's
    /// order and the next list's.
    let openPlaces: AlbumGridPlaces
    /// Where core places the kept card, under the drawn list's order and
    /// the next list's.
    let keptPlaces: AlbumGridPlaces

    /// The open card and the kept card share core's reads: when the grid
    /// keeps the open card on top, both take each of core's answers at once.
    init() {
        let reads = AlbumPlaceReads()
        openPlaces = AlbumGridPlaces(reads: reads)
        keptPlaces = AlbumGridPlaces(reads: reads)
    }

    /// Draws `source` when the grid draws no list yet.
    func start(_ source: AlbumGridSource) {
        if drawn == nil {
            drawn = source
        }
    }

    /// A layout pass measured `screen`: the drawn list's window fits it,
    /// once for each screen.
    func measured(_ screen: AlbumGridScreen, drawing list: AlbumList) {
        guard screen != self.screen else { return }
        self.screen = screen
        screen.fit(list)
    }

    /// The change to `source`, while the grid draws another list in its
    /// place.
    func change(to source: AlbumGridSource) -> AlbumGridListChange? {
        guard let drawn, drawn.list !== source.list else { return nil }
        return AlbumGridListChange(drawn: drawn, next: source)
    }

    /// Keeps the card that `shows` names on top, or none.
    func keep(_ shows: AlbumGridAnchorSlot?) {
        let card = shows?.card
        if card != kept {
            kept = card
        }
    }

    /// Where `change`'s next list opens, once a layout pass has measured the
    /// screen and core has placed `kept`, the card to keep on top, and `open`
    /// in the list, or could not; nil before then.
    func opening(
        of change: AlbumGridListChange,
        keeping kept: BridgeAlbumCard?,
        open: BridgeAlbumCard?
    ) -> AlbumGridOpening? {
        guard let screen else { return nil }
        let incoming = change.next
        var position: UInt64?
        if let kept {
            let request = incoming.placeRequest(of: kept)
            if !keptPlaces.failed(request) {
                guard let place = keptPlaces.answer(request) else {
                    return nil
                }
                position = place?.position
            }
        }
        if let open {
            let request = incoming.placeRequest(of: open)
            if !openPlaces.failed(request) {
                guard let place = openPlaces.answer(request) else {
                    return nil
                }
                position = position ?? place?.position
            }
        }
        return AlbumGridOpening(
            epoch: incoming.list.loadEpoch,
            position: position.map(Int.init) ?? change.drawn.list.topPosition,
            screen: screen,
            detailCard: open
        )
    }

    /// Opens `incoming`'s list at `opening`, and returns once every read of
    /// the list has answered there.
    func open(_ incoming: AlbumGridSource, at opening: AlbumGridOpening) async {
        incoming.list.setMarkedCards(opening.detailCard.map { [$0] } ?? [])
        await incoming.list.reopen(at: opening.position)
        await incoming.list.waitForAnswers()
    }

    /// Where `viewport`'s anchor goes in the rows of `change`'s next list,
    /// as the list has them now. The next list's rows have the detail of
    /// `open` under its card when the drawn rows have it.
    func carried(
        _ change: AlbumGridListChange,
        open: BridgeAlbumCard?,
        in viewport: AlbumGridViewport,
        models: AlbumGridModels
    ) -> BridgeAlbumGridCarry {
        listCarry(change, open: open, in: viewport, models: models).carry
    }

    private func listCarry(
        _ change: AlbumGridListChange,
        open: BridgeAlbumCard?,
        in viewport: AlbumGridViewport,
        models: AlbumGridModels
    ) -> AlbumGridListCarry {
        // A change keeps the slot on top also before the person has scrolled.
        switch viewport.held?.shows {
        // A slot whose row had not loaded has no card for core to place.
        case .placeholder:
            return AlbumGridListCarry(carry: .release)
        // The detail stands under the open card's place in the next list.
        case .detail, nil:
            return AlbumGridListCarry(carry: .keep)
        case .album(let albumId, let position, let sectionId):
            guard let drawn = viewport.drawn else {
                return AlbumGridListCarry(carry: .keep)
            }
            let incoming = change.next
            let names = rowNames(
                of: incoming,
                open: open,
                in: drawn,
                models: models
            )
            let card = BridgeAlbumCard(albumId: albumId, sectionId: sectionId)
            let request = incoming.placeRequest(of: card)
            guard
                let carry = viewport.carried(
                    BridgeAlbumCard(
                        albumId: albumId,
                        sectionId: request.sectionId
                    ),
                    from: position,
                    into: names,
                    placed: placed(request),
                    change: .order
                )
            else {
                albumGridListsLogger.error(
                    "The grid has drawn rows and lacks a height to lay the next list's rows out with; it keeps no slot on top"
                )
                return AlbumGridListCarry(carry: .release)
            }
            return AlbumGridListCarry(carry: carry, names: names)
        }
    }

    /// The detail `drawn`'s rows have, at the place `source` has its card
    /// when it is the open one.
    private func openDetail(
        of open: BridgeAlbumCard?,
        in source: AlbumGridSource,
        drawn: AlbumGridDrawn
    ) -> AlbumGridOpenCard? {
        guard let detail = drawn.names.detail, let open,
            detail.albumId == open.albumId,
            case .some(let place?) = openPlaces.answer(
                source.placeRequest(of: open)
            )
        else { return nil }
        return AlbumGridOpenCard(
            albumId: detail.albumId,
            position: Int(place.position),
            key: detail.key
        )
    }

    /// Draws `change`'s next list in place of the drawn list, with
    /// `viewport`'s anchor where core's crate carries it into that list's
    /// rows. Nothing changes while the crate says to wait, or once the grid
    /// draws another list than the one `change` replaces.
    func draw(
        _ change: AlbumGridListChange,
        open: BridgeAlbumCard?,
        in viewport: AlbumGridViewport,
        models: AlbumGridModels
    ) {
        guard drawn?.list === change.drawn.list else { return }
        let next = listCarry(change, open: open, in: viewport, models: models)
        if case .wait = next.carry { return }
        viewport.keepTopSlot()
        drawn = change.next
        switch next.carry {
        case .move(let anchor):
            guard let names = next.names,
                let shows = AlbumGridAnchorSlot(names.cell(anchor.slot.cell))
            else {
                preconditionFailure("a carry moves the anchor to a card")
            }
            viewport.carryAnchor(to: shows, delta: anchor.delta)
        case .release:
            albumGridListsLogger.info(
                "The new list holds no slot for what the grid keeps on top, \(String(describing: viewport.anchor?.slot)); the grid keeps no slot on top"
            )
            viewport.release()
        case .keep, .wait:
            break
        }
        keep(viewport.anchor?.shows)
    }
}

/// The card the grid keeps on top, in the drawn list.
extension AlbumGridLists {
    /// What the grid asks core to place for the kept card under `source`'s
    /// order, while it keeps one.
    func keptRequest(in source: AlbumGridSource) -> AlbumPlaceRequest? {
        kept.map(source.placeRequest(of:))
    }

    /// Follows where core places the kept card in `source`, the drawn list,
    /// as albums come or go before its row, until the calling task is
    /// cancelled.
    func followKept(
        in source: AlbumGridSource,
        library: Library,
        viewport: AlbumGridViewport,
        showError: @escaping @MainActor (any Error) -> Void
    ) async {
        guard let request = keptRequest(in: source) else { return }
        await keptPlaces.follow(request, in: library) { place in
            guard
                case .album(let id, let position, let section) = viewport
                    .anchor?
                    .shows,
                request.albumId == id
            else { return }
            guard let place else {
                albumGridListsLogger.info(
                    "Core places no card for the album on top, \(id); the grid keeps no slot on top"
                )
                viewport.albumOnTopLeft()
                return
            }
            if Int(place.position) != position || place.sectionId != section {
                viewport.requestLayout()
            }
        } showError: { error in
            showError(error)
        }
    }

    /// Where the card the grid keeps on top is: for a card with a detail, the
    /// place `details` gives the detail, else where core places the card in
    /// `source`, once it answers for that card and the `delivered` rows have
    /// the card there. The answer for the same album's card in another group
    /// is not this card's place.
    func keptPlace(
        among details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)],
        of source: AlbumGridSource,
        in delivered: ListViewDelivery<BridgeAlbumAppearance>?
    ) -> (card: BridgeAlbumCard, place: BridgeAlbumPlace)? {
        guard let kept else { return nil }
        if let detail = details.first(where: { $0.card == kept }) {
            return detail
        }
        guard
            case .some(let place?) = keptPlaces.answer(
                source.placeRequest(of: kept)
            ),
            delivered?.row(at: Int(place.position))?.id == kept.albumId
        else { return nil }
        return (kept, place)
    }

    /// The names at the places of `source`'s rows, as the list has them now,
    /// at the columns of `drawn`. The rows have the detail of `open` under its
    /// card when the drawn rows have it.
    private func rowNames(
        of source: AlbumGridSource,
        open: BridgeAlbumCard?,
        in drawn: AlbumGridDrawn,
        models: AlbumGridModels
    ) -> AlbumGridNames {
        let delivered = source.list.delivered
        return AlbumGridNames(
            model: models.model(
                totalCount: source.list.positionCount,
                grouping: source.grouping,
                metrics: drawn.metrics
            ),
            idAt: { delivered?.row(at: $0)?.id },
            detail: openDetail(of: open, in: source, drawn: drawn)
        )
    }

    /// What core says of where the kept card of `request` stands.
    private func placed(_ request: AlbumPlaceRequest) -> BridgeAlbumGridPlaced {
        keptPlaces.failed(request)
            ? .unread
            : BridgeAlbumGridPlaced(answer: keptPlaces.answer(request))
    }

    /// Whether the grid draws the rows the drawn list, `source`, has now,
    /// while it keeps a card on top, or keeps what it drew because those rows
    /// and core's place of the card answer from different states of the
    /// library. `detailCards` take their places from their details, which
    /// agree them with the rows.
    ///
    /// Rows that have the card where the anchor has it draw with no look at
    /// core's place, so that a scroll draws the grid no more often.
    func rows(
        of source: AlbumGridSource,
        open: BridgeAlbumCard?,
        detailCards: [BridgeAlbumCard],
        in viewport: AlbumGridViewport,
        models: AlbumGridModels
    ) -> AlbumGridRowsAnswer {
        guard
            case .album(let albumId, let position, let sectionId) = viewport
                .anchor?
                .shows,
            let drawn = viewport.drawn
        else { return .draws }
        let card = BridgeAlbumCard(albumId: albumId, sectionId: sectionId)
        let names = rowNames(
            of: source,
            open: open,
            in: drawn,
            models: models
        )
        let shown = names.has(
            albumId: albumId,
            sectionId: sectionId,
            at: position
        )
        guard shown != true, card == kept, !detailCards.contains(card),
            !source.list.readFailed
        else { return .draws }
        let request = source.placeRequest(of: card)
        let carry = viewport.carried(
            BridgeAlbumCard(albumId: albumId, sectionId: request.sectionId),
            from: position,
            into: names,
            placed: placed(request),
            change: .albums
        )
        guard case .wait(let wanted) = carry else { return .draws }
        return .waits(loading: wanted.map(Int.init))
    }
}
