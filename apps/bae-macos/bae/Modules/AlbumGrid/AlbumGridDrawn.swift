import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// The names at the places of one layout's rows, which core knows only by
/// list position: what the grid reads from the list's loaded rows.
struct AlbumGridNames {
    /// The list the rows are of.
    let list: ObjectIdentifier
    let model: AlbumGridModel
    /// The card that the list's window has at a position, with the artist
    /// whose group the window says its row is in; nil where the window has no
    /// row.
    let loadedCard: (Int) -> BridgeAlbumCard?
    /// The card whose detail the rows have.
    let detail: AlbumGridOpenCard?
    /// What the list's window says of the card the grid keeps on top, read
    /// with these rows.
    var anchorMark: AlbumGridAnchorMark?

    /// The id of the section of the card at `position`, nil in the flat grid:
    /// the loaded card's, or, with no loaded row to ask, that of the group the
    /// layout has there.
    func sectionId(at position: Int) -> String? {
        if let card = loadedCard(position) { return card.sectionId }
        return model.list.sectionOf(position: UInt64(position))
            .map { model.sections[Int($0)].id }
    }

    /// What shows in the card's place at `position`.
    func card(at position: Int) -> AlbumGridCell {
        if let card = loadedCard(position) {
            return .album(
                position: position,
                albumId: card.albumId,
                sectionId: card.sectionId
            )
        }
        return .placeholder(
            position: position,
            sectionId: sectionId(at: position)
        )
    }

    /// What shows in the place `cell` of the rows. Nil for the detail of no
    /// card, which the rows can't have, since the grid gives core a detail
    /// to lay out only from `detail`: a bug, which a layout pass and a carry
    /// of the anchor report.
    func cell(_ cell: BridgeAlbumGridCell) -> AlbumGridCell? {
        switch cell {
        case .card(let position):
            return card(at: Int(position))
        case .heading(let section):
            return .heading(model.sections[Int(section)])
        case .detail:
            return detail.map { .detail(albumId: $0.albumId) }
        }
    }

    /// The anchor on what shows where `anchor` is, nil where nothing does.
    func anchor(_ anchor: BridgeAlbumGridAnchor) -> AlbumGridAnchor? {
        guard let found = cell(anchor.slot.cell) else { return nil }
        guard let shows = AlbumGridAnchorSlot(found) else {
            preconditionFailure("the grid keeps a heading on top")
        }
        return AlbumGridAnchor(shows: shows, delta: anchor.delta)
    }

    /// The name of the slot that shows `cell`: the detail's is its key.
    func id(of cell: AlbumGridCell) -> AlbumGridCell.Identity {
        if case .detail = cell, let detail { return .detail(detail.key) }
        return cell.id
    }

    /// `slot` as core names it, nil when the rows have no place for it.
    func coreSlot(of slot: AlbumGridSlot) -> BridgeAlbumGridSlot? {
        switch slot {
        case .position(let position, let sectionId):
            guard self.sectionId(at: position) == sectionId else { return nil }
            return .card(UInt64(position))
        case .detail(let albumId):
            guard let detail, detail.albumId == albumId else { return nil }
            return .detail(UInt64(detail.position))
        }
    }

    /// Whether the list's window says that the card `shows` keeps has left
    /// its position. A write changes the list's rows and core's place of a
    /// card in either order, so the window can say so before core places the
    /// card anew.
    func hasLeft(_ shows: AlbumGridAnchorSlot) -> Bool {
        guard case .album(_, let position, _) = shows,
            let anchorMark, anchorMark.card == shows.card
        else { return false }
        return bridgeAlbumGridWindowMoved(
            window: anchorMark.window,
            position: UInt64(position)
        )
    }

    /// Where the rows have what the grid keeps on top, nil when they have no
    /// place for it: a position the card has left is none.
    func coreSlot(keeping shows: AlbumGridAnchorSlot) -> BridgeAlbumGridSlot? {
        hasLeft(shows) ? nil : coreSlot(of: shows.slot)
    }

    /// The place of the rows that `slot` names, nil when no place does.
    func place(of slot: AlbumGridSlot) -> BridgeAlbumGridCell? {
        coreSlot(of: slot)?.cell
    }

    /// The place of the rows that shows what `cell` shows: the card or
    /// placeholder at the same list position and section, the heading of the
    /// same section, or the detail for the same album.
    func place(showing cell: AlbumGridCell) -> BridgeAlbumGridCell? {
        switch cell {
        case .album(let position, _, let sectionId),
            .placeholder(let position, let sectionId):
            place(of: .position(position, sectionId: sectionId))
        case .detail(let albumId):
            place(of: .detail(albumId: albumId))
        case .heading(let section):
            model.group(of: section.id)
                .map { .heading(section: UInt32($0)) }
        }
    }
}

/// What the list's window says of a card the grid keeps on top.
struct AlbumGridAnchorMark {
    let card: BridgeAlbumCard
    let window: BridgeAlbumGridWindowMark
}

/// A slot the grid builds, and where the rows lay it out, from the top of the
/// first row.
struct AlbumGridPlacedCell {
    let cell: AlbumGridCell
    let frame: CGRect
    let id: AlbumGridCell.Identity
    /// Where core starts it in the pass's motion.
    let from: BridgeAlbumGridPose?
}

/// One layout pass of the grid, with the names at the places of its rows.
struct AlbumGridDrawn {
    let metrics: BridgeAlbumGridMetrics
    let pass: BridgeAlbumGridPass
    let names: AlbumGridNames

    /// The rows the pass laid out.
    var laid: BridgeAlbumGridLaid { pass.laid }

    /// Whether both lay the same rows out; two passes with no rows do.
    static func sameRows(_ first: AlbumGridDrawn?, _ second: AlbumGridDrawn?)
        -> Bool
    {
        switch (first, second) {
        case (nil, nil): true
        case (let first?, let second?):
            first.laid.sameRows(other: second.laid)
        case (_?, nil), (nil, _?): false
        }
    }

    /// Where the rows put the place `cell`, from the top of the first row.
    func frame(of cell: BridgeAlbumGridCell?) -> CGRect? {
        guard let cell else { return nil }
        return laid.frame(cell: cell)?.rect
    }

    /// Where the rows put the slot `slot`.
    func frame(of slot: AlbumGridSlot) -> CGRect? {
        frame(of: names.place(of: slot))
    }

    /// `cells`, each with what shows there. A detail of no card shows
    /// nothing, and `detailOfNoCard` hears of it.
    func named(
        _ cells: [BridgeAlbumGridPlacedCell],
        detailOfNoCard: () -> Void
    ) -> [AlbumGridPlacedCell] {
        cells.compactMap { placed in
            guard let cell = names.cell(placed.cell) else {
                detailOfNoCard()
                return nil
            }
            return AlbumGridPlacedCell(
                cell: cell,
                frame: placed.frame.rect,
                id: names.id(of: cell),
                from: placed.from
            )
        }
    }
}

extension BridgeAlbumGridSlot {
    /// The place of the rows the slot names.
    var cell: BridgeAlbumGridCell {
        switch self {
        case .card(let position): .card(position: position)
        case .detail(let position): .detail(position: position)
        }
    }
}

extension BridgeAlbumGridPose {
    /// Where the pose stands in the grid's document, in a grid that reads in
    /// `direction`.
    func inDocument(_ direction: LayoutDirection)
        -> (frame: CGRect, opacity: CGFloat)
    {
        (frame.rect.inDocument(direction), opacity)
    }
}

extension BridgeRect {
    init(_ rect: CGRect) {
        self.init(
            left: rect.minX,
            top: rect.minY,
            width: rect.width,
            height: rect.height
        )
    }

    var rect: CGRect {
        CGRect(x: left, y: top, width: width, height: height)
    }
}

extension CGRect {
    /// Where the rows' frame stands in the grid's document, in a grid that
    /// reads in `direction`: the rows count x from the side where a row
    /// starts, and so does the document (`NSView.countX(from:)`).
    func inDocument(_ direction: LayoutDirection) -> CGRect {
        direction.placed(
            offsetBy(dx: 0, dy: albumGridRingReach),
            inWidth: 0
        )
    }

    /// Where the top of the rows' frame stands in the grid's document.
    var documentTop: CGFloat { minY + albumGridRingReach }

    /// Where a frame of the grid's document stands in the rows.
    func inRows(_ direction: LayoutDirection) -> CGRect {
        direction.placed(
            offsetBy(dx: 0, dy: -albumGridRingReach),
            inWidth: 0
        )
    }
}

extension NSView {
    /// Counts x in this view from the side where a row starts: from right to
    /// left its right edge is x 0, so that a frame in it keeps its place as
    /// the view's width changes. `LayoutDirection.placed(_:inWidth:)` with a
    /// width of 0 gives a frame's place in such a view.
    func countX(from direction: LayoutDirection) {
        setBoundsOrigin(
            NSPoint(
                x: direction == .rightToLeft ? -frame.width : 0,
                y: bounds.origin.y
            )
        )
    }
}
