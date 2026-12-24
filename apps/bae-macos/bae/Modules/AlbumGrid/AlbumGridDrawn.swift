import BaeKit
import CoreGraphics

/// The names at the places of one layout's rows, which core knows only by
/// list position: what the grid reads from the list's loaded rows.
struct AlbumGridNames {
    let model: AlbumGridModel
    /// The album the list holds at a position, nil where its window holds no
    /// row.
    let idAt: (Int) -> String?
    /// The card whose detail the rows have.
    let detail: AlbumGridOpenCard?

    /// The id of the section of the card at `position`; nil in the flat grid.
    func sectionId(at position: Int) -> String? {
        model.list.sectionOf(position: UInt64(position))
            .map { model.sections[Int($0)].id }
    }

    /// What shows in the card's place at `position`, in the group of the
    /// artist `sectionId`.
    private func card(at position: Int, sectionId: String?) -> AlbumGridCell {
        idAt(position)
            .map {
                .album(position: position, albumId: $0, sectionId: sectionId)
            }
            ?? .placeholder(position: position, sectionId: sectionId)
    }

    /// What shows in a place the pass built, whose section core gives.
    func cell(showingIn placed: BridgeAlbumGridPlacedCell) -> AlbumGridCell {
        guard case .card(let position) = placed.cell else {
            return cell(placed.cell)
        }
        return card(
            at: Int(position),
            sectionId: placed.section.map { model.sections[Int($0)].id }
        )
    }

    /// The list position that now has the slot `id`, looking outward from
    /// `position` through the rows the list's window holds; nil when they
    /// don't have it.
    func position(of id: AlbumGridCell.Identity, near position: Int) -> Int? {
        let count = model.totalCount
        guard count > 0 else { return nil }
        let start = min(position, count - 1)
        var distance = 0
        while true {
            let held = Set([start - distance, start + distance])
                .filter { (0..<count).contains($0) && idAt($0) != nil }
            if let found = held.first(where: {
                self.id(of: cell(.card(position: UInt64($0)))) == id
            }) {
                return found
            }
            if held.isEmpty && distance > 0 { return nil }
            distance += 1
        }
    }

    /// What shows in the place `cell` of the rows.
    func cell(_ cell: BridgeAlbumGridCell) -> AlbumGridCell {
        switch cell {
        case .card(let position):
            return card(
                at: Int(position),
                sectionId: sectionId(at: Int(position))
            )
        case .heading(let section):
            return .heading(model.sections[Int(section)])
        case .detail:
            guard let detail else {
                preconditionFailure("the rows have a detail of no card")
            }
            return .detail(albumId: detail.albumId)
        }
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

    /// Where the rows have what the grid keeps on top, nil when they have no
    /// place for it. A write changes the list's rows and core's place of a
    /// card in either order, so in between the two the anchored album's
    /// position can show another album, which is no place for the anchor.
    func coreSlot(keeping shows: AlbumGridAnchorSlot) -> BridgeAlbumGridSlot? {
        if case .album(let albumId, let position, _, _) = shows,
            let there = idAt(position), there != albumId
        {
            return nil
        }
        return coreSlot(of: shows.slot)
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

/// A slot the grid builds, and where the rows lay it out, from the top of the
/// first row.
struct AlbumGridPlacedCell {
    let cell: AlbumGridCell
    let frame: CGRect
    let id: AlbumGridCell.Identity
    /// The place of the rows it stands in.
    let place: BridgeAlbumGridCell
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

    /// `cells`, each with what shows there.
    func named(_ cells: [BridgeAlbumGridPlacedCell]) -> [AlbumGridPlacedCell] {
        cells.map { placed in
            let cell = names.cell(showingIn: placed)
            return AlbumGridPlacedCell(
                cell: cell,
                frame: placed.frame.rect,
                id: names.id(of: cell),
                place: placed.cell,
                from: placed.from
            )
        }
    }

    /// The anchor on what shows where `anchor` is.
    func anchor(_ anchor: BridgeAlbumGridAnchor) -> AlbumGridAnchor {
        guard let shows = AlbumGridAnchorSlot(names.cell(anchor.slot.cell))
        else {
            preconditionFailure("the grid keeps a heading on top")
        }
        return AlbumGridAnchor(shows: shows, delta: anchor.delta)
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
    /// Where the pose stands in the grid's document.
    var inDocument: (frame: CGRect, opacity: CGFloat) {
        (frame.rect.inDocument, opacity)
    }
}

extension BridgeAlbumGridRect {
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
    /// Where the rows' frame stands in the grid's document.
    var inDocument: CGRect {
        offsetBy(dx: 0, dy: albumGridRingReach)
    }

    /// Where a frame of the grid's document stands in the rows.
    var inRows: CGRect {
        offsetBy(dx: 0, dy: -albumGridRingReach)
    }
}
