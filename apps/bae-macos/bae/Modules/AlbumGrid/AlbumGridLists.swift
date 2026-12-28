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
    public var groupByArtist: Bool { list.readsHeadings }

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

    /// What the list's last answer says of `card`, none when it doesn't name
    /// the card.
    func windowMark(
        of card: BridgeAlbumCard
    ) -> BridgeAlbumGridWindowMark? {
        windowMark(list.markedRow(of: card))
    }

    /// As `windowMark(of:)`, for the grid that keeps `card` on top at
    /// `position`. The first answer that names the card draws the grid again
    /// only when it names the card anywhere but at `position` in the card's
    /// group.
    func windowMark(
        of card: BridgeAlbumCard,
        keptAt position: Int
    ) -> BridgeAlbumGridWindowMark? {
        let inGroup =
            place(at: position).map { $0.sectionId == card.sectionId } ?? false
        return windowMark(
            list.markedRow(of: card, drawnAt: inGroup ? position : nil)
        )
    }

    private func windowMark(
        _ marked: BridgeAlbumMarkedRow?
    ) -> BridgeAlbumGridWindowMark? {
        guard let window = list.delivered, let marked else { return nil }
        return BridgeAlbumGridWindowMark(
            start: UInt64(window.start),
            rowCount: UInt64(window.rows.count),
            row: marked.row?.index
        )
    }

    /// Where the list's last answer marks `card`, in the group that answer
    /// gives the marked row; nil while the answer doesn't name the card or its
    /// window lacks it.
    func markedPlace(of card: BridgeAlbumCard) -> BridgeAlbumPlace? {
        guard let window = list.delivered,
            let marked = list.markedRow(of: card), let row = marked.row
        else { return nil }
        return BridgeAlbumPlace(
            position: UInt64(window.start) + row.index,
            sectionId: row.sectionId
        )
    }

    /// `position` with the group of the artist that has it, no group in the
    /// flat grid: the group of the window's row, so that a detail there is in
    /// its card's group, or, with no row in the window, that of the artists'
    /// groups; nil while those end before it.
    func place(at position: Int) -> BridgeAlbumPlace? {
        guard case .byArtist(let sections) = grouping else {
            return BridgeAlbumPlace(
                position: UInt64(position),
                sectionId: nil
            )
        }
        if let card = list.loadedCards()(position) {
            return BridgeAlbumPlace(
                position: UInt64(position),
                sectionId: card.sectionId
            )
        }
        // The grid places a detail before it has measured its columns, so
        // core finds the group from the groups, with no list of rows.
        return
            bridgeAlbumGridSectionOf(
                position: UInt64(position),
                groups: sections.map(\.gridPositions)
            )
            .map {
                BridgeAlbumPlace(
                    position: UInt64(position),
                    sectionId: sections[Int($0)].id
                )
            }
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
    /// The grid keeps what it drew. `loading` is where core places the card
    /// that it keeps on top, or whose detail it does, when the list has no row
    /// there yet.
    case waits(loading: Int?)
}

/// What the grid's last read of the drawn list's rows said of the rows it
/// keeps loaded.
private struct AlbumGridRowsRead {
    let answer: AlbumGridRowsAnswer
    /// Where the details that the grid shows are.
    let details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)]
    let epoch: LoadEpoch
}

/// A row of a list that the grid keeps loaded: that of a card it keeps on
/// top, or of the card under a detail it keeps there.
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

/// The card on top that a carry takes into other rows.
struct AlbumGridCarryStart {
    let card: BridgeAlbumCard
    /// The card's position in the drawn rows.
    let position: Int
    /// How far past the top of the card's row the view starts.
    let delta: CGFloat
    let drawn: AlbumGridDrawn
    /// The open album's card, whose detail the other rows have too.
    let open: BridgeAlbumCard?
}

/// Where the grid's anchor goes into the rows of the next list.
enum AlbumGridListCarry: Equatable {
    /// The anchor stays as it is.
    case keeps
    case moves(AlbumGridAnchor)
    /// The grid keeps no slot on top.
    case releases
    /// The grid draws the list before until the next one can place it.
    case waits
}

/// Where a list that replaces the drawn one opens: at its first row for a
/// grid at its top, else at the position of the card the grid keeps on top,
/// or else of the open album's card, or else of the drawn list's first row on
/// screen.
struct AlbumGridOpening: Equatable {
    // periphery:ignore - part of what makes two openings equal: compared, never read.
    let epoch: LoadEpoch
    let position: Int
    /// The screen the next list's window is sized to.
    let screen: AlbumGridScreen
    /// The open album's card, which the next list marks from its first rows.
    let detailCard: BridgeAlbumCard?
    /// The card to keep on top, which the next list marks from its first rows.
    let keptCard: BridgeAlbumCard?
}

/// The list the album grid draws, and where core places the card it keeps
/// on top and the open album's card, in that list and in the list that
/// replaces it.
///
/// The grid keeps drawing a list until it can draw the library's next one
/// with the kept card, if any, where it stands on screen, and with the open
/// album's detail: core has placed the kept and open cards in the new list, or
/// could not, the new list's reads have answered where it opens, and its
/// window marks the kept card there and places the open album's detail. Then
/// it draws the new list in one step.
@MainActor
@Observable
final class AlbumGridLists {
    /// The list the grid draws; nil until the grid first shows one.
    var drawn: AlbumGridSource? {
        access(keyPath: \.drawn)
        return drawnSource
    }
    @ObservationIgnored
    private var drawnSource: AlbumGridSource?
    /// The card the grid keeps on top, while it keeps one.
    var kept: BridgeAlbumCard? {
        access(keyPath: \.kept)
        return keptCard
    }
    /// `kept`, read with no observation by the layout pass, which sets it.
    @ObservationIgnored
    private var keptCard: BridgeAlbumCard?
    /// The album whose detail the grid keeps on top, while it keeps one.
    @ObservationIgnored
    private var keptDetail: String?
    /// The row the drawn list keeps loaded for the grid: the one the grid's
    /// last read of its rows waits for, or that of the card of the detail on
    /// top.
    private(set) var keptRow: AlbumGridKeptRow?
    @ObservationIgnored
    private var rowsRead: AlbumGridRowsRead?
    /// The card whose place a change of the columns' width stopped short of,
    /// while the next change of the width would go back to it.
    private(set) var stopped: BridgeAlbumCard?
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

    /// Takes `source` as the drawn list when the grid has none. The grid's
    /// first pass draws `source` already, so no view draws again for this.
    func start(_ source: AlbumGridSource) {
        if drawnSource == nil {
            drawnSource = source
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

    /// Keeps the card or the detail that `scroll` keeps on top, and the card
    /// its columns stopped short of, or none.
    func keep(_ scroll: AlbumGridScrollState) {
        let card = scroll.anchor?.shows.card
        if card != keptCard {
            withMutation(keyPath: \.kept) { keptCard = card }
        }
        keptDetail = scroll.anchor?.shows.detailAlbumId
        let short = scroll.stoppedShortOf?.shows.card
        if short != stopped {
            stopped = short
        }
        updateKeptRow()
    }

    /// Where `change`'s next list opens, once a layout pass has measured the
    /// screen and core has placed `kept`, the card to keep on top, and `open`
    /// in the list, or could not; nil before then. `atTop` says the grid
    /// stands at its top, where it shows the next list from its first row.
    func opening(
        of change: AlbumGridListChange,
        keeping kept: BridgeAlbumCard?,
        open: BridgeAlbumCard?,
        atTop: Bool
    ) -> AlbumGridOpening? {
        guard let screen else { return nil }
        let incoming = change.next
        let placed = [(kept, keptPlaces), (open, openPlaces)]
            .compactMap { card, places in
                card.map { places.placed(incoming.placeRequest(of: $0)) }
            }
        guard !placed.contains(.unanswered) else { return nil }
        let position = placed.lazy
            .compactMap {
                if case .at(let position) = $0 {
                    Int(position)
                }
                else {
                    nil
                }
            }
            .first
        return AlbumGridOpening(
            epoch: incoming.list.loadEpoch,
            position: atTop ? 0 : position ?? change.drawn.list.topPosition,
            screen: screen,
            detailCard: open,
            keptCard: kept
        )
    }

    /// Opens `incoming`'s list at `opening`, and returns once every read of
    /// the list has answered there.
    func open(_ incoming: AlbumGridSource, at opening: AlbumGridOpening) async {
        incoming.list.setMarkedCards(
            [opening.detailCard, opening.keptCard].compactMap(\.self)
        )
        await incoming.list.reopen(at: opening.position)
        await incoming.list.waitForAnswers()
    }

    /// Where `held`'s anchor goes in the rows of `change`'s next list, as the
    /// list has them now. The next list's rows have the detail of `open` under
    /// its card when the drawn rows have it. The grid waits while a read of
    /// the next list has failed, and until that list can place `open`'s
    /// detail.
    func carried(
        _ change: AlbumGridListChange,
        open: BridgeAlbumCard?,
        in held: AlbumGridState
    ) -> AlbumGridListCarry {
        let viewport = held.viewport
        let models = held.models
        let details = AlbumGridDetails(
            held: held,
            source: change.next,
            openCard: open
        )
        if change.next.list.readFailed || details.openWaits {
            return .waits
        }
        if let drawn = viewport.drawn,
            awaitsGroups(
                of: change.next,
                drawn: drawn,
                models: models
            )
        {
            return .waits
        }
        guard let anchor = viewport.held else { return .keeps }
        switch anchor.shows {
        // A slot whose row had not loaded has no card for core to place.
        case .placeholder:
            return .releases
        // The detail stands under the open card's place in the next list.
        case .detail:
            return .keeps
        case .album(let albumId, let position, let sectionId):
            guard let drawn = viewport.drawn else { return .keeps }
            let (carry, names) = coreCarry(
                AlbumGridCarryStart(
                    card: BridgeAlbumCard(
                        albumId: albumId,
                        sectionId: sectionId
                    ),
                    position: position,
                    delta: anchor.delta,
                    drawn: drawn,
                    open: open
                ),
                into: change.next,
                change: .order,
                in: viewport,
                models: models
            )
            switch carry {
            case .keep: return .keeps
            case .move(let carried):
                if let anchor = names.anchor(carried) {
                    return .moves(anchor)
                }
                viewport.reportBug(
                    "carry the album on top into other rows",
                    "the rows keep a detail of no card on top"
                )
                return .releases
            case .release: return .releases
            case .wait: return .waits
            }
        }
    }

    /// Where core's crate carries the anchor on `start`'s card into the rows
    /// of `source`, which differ from the drawn ones by `change`, with the
    /// names at the places of those rows.
    private func coreCarry(
        _ start: AlbumGridCarryStart,
        into source: AlbumGridSource,
        change: BridgeAlbumGridChange,
        in viewport: AlbumGridViewport,
        models: AlbumGridModels
    ) -> (BridgeAlbumGridCarry, AlbumGridNames) {
        let names = rowNames(
            of: source,
            open: start.open,
            in: start.drawn,
            models: models
        )
        let carry = viewport.carried(
            from: start,
            into: names,
            placed: keptPlaces.placed(source.placeRequest(of: start.card)),
            window: source.windowMark(of: start.card),
            change: change
        )
        return (carry, names)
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

    /// Draws `change`'s next list in place of the drawn list, with `held`'s
    /// anchor where core's crate carries it into that list's rows. Nothing
    /// changes while `carried` says to wait, or once the grid draws another
    /// list than the one `change` replaces.
    func draw(
        _ change: AlbumGridListChange,
        open: BridgeAlbumCard?,
        in held: AlbumGridState
    ) {
        guard drawn?.list === change.drawn.list else { return }
        let carry = carried(change, open: open, in: held)
        if carry == .waits { return }
        let viewport = held.viewport
        viewport.leavesList()
        // The rows read were those of the list the grid leaves.
        rowsRead = nil
        withMutation(keyPath: \.drawn) { drawnSource = change.next }
        switch carry {
        case .moves(let anchor):
            viewport.carryAnchor(to: anchor.shows, delta: anchor.delta)
        case .releases:
            albumGridListsLogger.info(
                "The grid stands at its top, or the new list holds no slot for \(String(describing: viewport.anchor?.slot)); the grid keeps no slot on top"
            )
            viewport.release()
        case .keeps, .waits:
            break
        }
        keep(viewport.state)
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
    /// until the calling task is cancelled: the grid waits for the rows at
    /// that place when the list's window lacks the card, and keeps no slot on
    /// top once core places the card nowhere.
    func followKept(
        in source: AlbumGridSource,
        library: Library,
        viewport: AlbumGridViewport,
        showError: @escaping @MainActor (any Error) -> Void
    ) async {
        guard let request = keptRequest(in: source) else { return }
        await keptPlaces.follow(request, in: library) { place in
            guard place == nil,
                case .album(let id, _, _) = viewport.anchor?.shows,
                request.albumId == id
            else { return }
            albumGridListsLogger.info(
                "Core places no card for the album on top, \(id); the grid keeps no slot on top"
            )
            viewport.albumOnTopLeft()
        } showError: { error in
            showError(error)
        }
    }

    /// What the grid asks core to place for the card its columns stopped short
    /// of under `source`'s order, while there is one.
    func stoppedRequest(in source: AlbumGridSource) -> AlbumPlaceRequest? {
        stopped.map(source.placeRequest(of:))
    }

    /// Follows where core places the card the columns stopped short of in
    /// `source`, the drawn list, until the calling task is cancelled.
    func followStopped(
        in source: AlbumGridSource,
        library: Library,
        showError: @escaping @MainActor (any Error) -> Void
    ) async {
        guard let request = stoppedRequest(in: source) else { return }
        await keptPlaces.follow(request, in: library, showError: showError)
    }

    /// Core's answer for the card that the columns of `viewport` stopped short
    /// of, in `source`: nil before core answers, and an answer of nil when
    /// core places no such card.
    func stoppedPlace(
        of source: AlbumGridSource,
        in viewport: AlbumGridViewport
    ) -> BridgeAlbumPlace?? {
        guard let card = viewport.state.stoppedShortOf?.shows.card
        else { return nil }
        return keptPlaces.answer(source.placeRequest(of: card))
    }

    /// Where the card the grid keeps on top is: for a card with a detail, the
    /// place `details` gives the detail, else where the window of `source`'s
    /// list marks the card.
    func keptPlace(
        among details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)],
        of source: AlbumGridSource
    ) -> (card: BridgeAlbumCard, place: BridgeAlbumPlace)? {
        guard let kept else { return nil }
        if let detail = details.first(where: { $0.card == kept }) {
            return detail
        }
        guard let place = source.markedPlace(of: kept) else { return nil }
        return (kept, place)
    }

    /// What the window of `source`'s list says of the card `viewport`'s anchor
    /// keeps, none while the anchor is on no card or no answer names it.
    func anchorMark(
        of source: AlbumGridSource,
        in viewport: AlbumGridViewport
    ) -> AlbumGridAnchorMark? {
        guard let shows = viewport.anchor?.shows,
            case .album(_, let position, _) = shows,
            let card = shows.card,
            let window = source.windowMark(of: card, keptAt: position)
        else { return nil }
        return AlbumGridAnchorMark(card: card, window: window)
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
        return AlbumGridNames(
            list: ObjectIdentifier(source.list),
            model: models.model(
                totalCount: source.list.positionCount,
                grouping: source.grouping,
                metrics: drawn.metrics
            ),
            loadedCard: source.list.loadedCards(),
            detail: openDetail(of: open, in: source, drawn: drawn)
        )
    }

    /// Where `details` place the detail of `albumId`, the one on top, none
    /// while no detail is there or `details` have no place for it.
    private func detailOnTop(
        _ albumId: String?,
        among details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)]
    ) -> BridgeAlbumPlace? {
        details.first { $0.card.albumId == albumId }?.place
    }

    /// Keeps loaded the row that `answer` waits for, or that of the card of
    /// the detail on top where `details` place it, which the grid follows
    /// though the card is above the view. That row stays loaded as the grid
    /// draws the detail at a new place, before the cards there have loaded
    /// their own rows.
    func keepRow(
        for answer: AlbumGridRowsAnswer,
        details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)],
        of list: AlbumList
    ) {
        rowsRead = AlbumGridRowsRead(
            answer: answer,
            details: details,
            epoch: list.loadEpoch
        )
        updateKeptRow()
    }

    private func updateKeptRow() {
        let row = rowsRead.flatMap { read -> AlbumGridKeptRow? in
            let awaited: Int? =
                if case .waits(loading: let loading) = read.answer { loading }
                else { nil }
            let position =
                awaited
                ?? detailOnTop(keptDetail, among: read.details)
                .map { Int($0.position) }
            return position.map {
                AlbumGridKeptRow(epoch: read.epoch, position: $0)
            }
        }
        if row != keptRow {
            keptRow = row
        }
    }

    /// Whether the grid draws the rows the drawn list, `source`, has now, or
    /// keeps what it drew: until the list's window is under its artists'
    /// groups, and, while it keeps a card on top, until the window has that
    /// card. While it keeps a detail on top, and `details` move it, until the
    /// list has the row at its card's new place. The cards of `details` take
    /// their places from their details, which agree them with the rows.
    ///
    /// Rows whose window has the card, or whose list has yet to say whether it
    /// has it, draw with no look at the kept card, so that a scroll draws the
    /// grid no more often. An answer that first names the card where the
    /// anchor has it draws the grid no more either: the grid drew it there
    /// already.
    func rows(
        of source: AlbumGridSource,
        open: BridgeAlbumCard?,
        details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)],
        in viewport: AlbumGridViewport,
        models: AlbumGridModels
    ) -> AlbumGridRowsAnswer {
        guard let drawn = viewport.drawn else { return .draws }
        if awaitsGroups(
            of: source,
            drawn: drawn,
            models: models
        ) {
            return .waits(loading: nil)
        }
        guard let anchor = viewport.anchor else { return .draws }
        if let place = detailOnTop(
            anchor.shows.detailAlbumId,
            among: details
        ) {
            // The grid draws the detail at another place only with the row
            // there.
            guard
                Int(place.position) != drawn.names.detail?.position,
                source.list.loadedCards()(Int(place.position)) == nil,
                !source.list.readFailed
            else { return .draws }
            return .waits(loading: Int(place.position))
        }
        guard
            case .album(let albumId, let position, let sectionId) = anchor.shows
        else { return .draws }
        let card = BridgeAlbumCard(albumId: albumId, sectionId: sectionId)
        guard let mark = source.windowMark(of: card, keptAt: position),
            mark.row == nil, card == keptCard,
            !details.contains(where: { $0.card == card }),
            !source.list.readFailed
        else { return .draws }
        let (carry, _) = coreCarry(
            AlbumGridCarryStart(
                card: card,
                position: position,
                delta: anchor.delta,
                drawn: drawn,
                open: open
            ),
            into: source,
            change: .albums,
            in: viewport,
            models: models
        )
        guard case .wait(let wanted) = carry else { return .draws }
        return .waits(loading: wanted.map(Int.init))
    }

    /// Whether the rows the window of `source`'s list has and the artists'
    /// groups come from different states of the library, so that the rows
    /// would stand under other artists. A list with a failed read draws what
    /// it has. The groups are compared at the columns of `drawn`.
    private func awaitsGroups(
        of source: AlbumGridSource,
        drawn: AlbumGridDrawn,
        models: AlbumGridModels
    ) -> Bool {
        guard !source.list.readFailed, case .byArtist = source.grouping,
            let window = source.list.delivered
        else { return false }
        let model = models.model(
            totalCount: source.list.positionCount,
            grouping: source.grouping,
            metrics: drawn.metrics
        )
        return !model.list.agreesWithWindow(
            window: source.list.windowGroups,
            end: UInt64(window.end)
        )
    }
}
