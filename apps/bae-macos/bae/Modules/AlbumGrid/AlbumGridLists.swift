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

    /// The card of the album `albumId` as the list marks it: in the group of
    /// the artist `sectionId` when the list groups by artist.
    func listCard(albumId: String, sectionId: String?) -> BridgeAlbumCard {
        BridgeAlbumCard(
            albumId: albumId,
            sectionId: groupByArtist ? sectionId : nil
        )
    }

    /// Whether the list can mark `card`: a grouped grid's card is in one
    /// artist's group, which the person's choice or core's place for it
    /// names.
    func marks(_ card: BridgeAlbumCard) -> Bool {
        !groupByArtist || card.sectionId != nil
    }

    /// What the grid asks core to place: `card`'s album under this list's
    /// order, in the card's artist's group when the list groups by artist,
    /// else the album's first card.
    func placeRequest(of card: AlbumGridCard) -> AlbumPlaceRequest {
        AlbumPlaceRequest(
            albumId: card.albumId,
            sectionId: groupByArtist ? card.sectionId : nil,
            sortCriteria: sortCriteria,
            groupByArtist: groupByArtist
        )
    }
}

/// An album's card: its album, and the artist's group it is in when the
/// grid groups by artist.
struct AlbumGridCard: Equatable {
    let albumId: String
    let sectionId: String?
}

/// The library's next list, while the grid draws the list before it.
struct AlbumGridListChange {
    let drawn: AlbumGridSource
    let next: AlbumGridSource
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
/// and open cards in the new list, and the new list's reads have answered
/// at the kept card. Then it draws the new list in one step.
@MainActor
@Observable
final class AlbumGridLists {
    /// The list the grid draws; nil until the grid first shows one.
    private(set) var drawn: AlbumGridSource?
    /// The card the grid keeps on top, while it keeps one.
    private(set) var kept: AlbumGridCard?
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
        var card: AlbumGridCard?
        if case .album(let albumId, _, let sectionId, _) = shows {
            card = AlbumGridCard(albumId: albumId, sectionId: sectionId)
        }
        if card != kept {
            kept = card
        }
    }

    /// Where `change`'s next list opens, once a layout pass has measured the
    /// screen and core has placed the kept card and `open` in the list; nil
    /// before then.
    func opening(
        of change: AlbumGridListChange,
        open: AlbumGridCard?
    ) -> AlbumGridOpening? {
        guard let screen else { return nil }
        let incoming = change.next
        var position: UInt64?
        if let kept {
            guard let place = keptPlaces.answer(incoming.placeRequest(of: kept))
            else { return nil }
            position = place?.position
        }
        var detailCard: BridgeAlbumCard?
        if let open {
            guard let place = openPlaces.answer(incoming.placeRequest(of: open))
            else { return nil }
            position = position ?? place?.position
            let card = incoming.listCard(
                albumId: open.albumId,
                sectionId: place?.sectionId
            )
            if incoming.marks(card) { detailCard = card }
        }
        return AlbumGridOpening(
            epoch: incoming.list.loadEpoch,
            position: position.map(Int.init) ?? change.drawn.list.topPosition,
            screen: screen,
            detailCard: detailCard
        )
    }

    /// Opens `incoming`'s list at `opening`, and returns once every read of
    /// the list has answered there.
    func open(_ incoming: AlbumGridSource, at opening: AlbumGridOpening) async {
        incoming.list.setDetailCards(opening.detailCard.map { [$0] } ?? [])
        await incoming.list.reopen(at: opening.position)
        await incoming.list.waitForAnswers()
    }

    /// Draws `change`'s next list in place of the drawn list, with
    /// `viewport`'s anchor on the kept card's place in it, so that the card
    /// stays where it is on screen. An anchor on the open album's detail
    /// stays, and the detail stands under the open card's place in the next
    /// list. Nothing changes once the grid draws another list than the one
    /// `change` replaces.
    func draw(_ change: AlbumGridListChange, in viewport: AlbumGridViewport) {
        guard drawn?.list === change.drawn.list else { return }
        let incoming = change.next
        drawn = incoming
        switch viewport.anchor?.shows {
        case .album(let albumId, _, _, _):
            if let kept,
                case .some(let place?) = keptPlaces.answer(
                    incoming.placeRequest(of: kept)
                )
            {
                viewport.carryAnchoredAlbum(
                    kept,
                    to: Int(place.position),
                    sectionId: place.sectionId
                )
            }
            else {
                albumGridListsLogger.info(
                    "The new list holds no card of the album on top, \(albumId); the grid keeps no slot on top"
                )
                viewport.release()
            }
        case .placeholder:
            viewport.release()
        case .detail, nil:
            break
        }
        keep(viewport.anchor?.shows)
    }
}
