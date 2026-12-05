import BaeKit
import Foundation

/// One slot of the album grid, which places its slots left to right and top
/// to bottom, `columnCount` to a row.
enum AlbumGridCell: Identifiable, Equatable {
    /// An artist's heading, with the picture and album count of its group.
    case heading(BridgeLibraryBrowseSection)
    case sectionFiller(sectionId: String, index: Int)
    /// The album at `position` in the list.
    case album(position: Int, albumId: String, sectionId: String? = nil)
    /// A position whose row the list's window does not hold, in the group of
    /// the artist `sectionId` when the grid groups by artist.
    case placeholder(position: Int, sectionId: String? = nil)
    /// The open album's detail, first in the row under that album's row and
    /// drawn across the whole row.
    case detail(albumId: String)
    /// An empty slot completing a row the detail needs whole: the open
    /// album's row when it is the grid's short last row, and the detail's own.
    case filler(albumId: String, index: Int)

    /// A slot's identity includes its artist section. Within that section, a
    /// column count that moves an album to another row moves the same view.
    /// A detail's identity is its key: the album it opened for. Opening
    /// another album of the same row keeps the key, and the slot shows the new
    /// album in place; an album of another row opens a detail of its own while
    /// the old one closes.
    enum Identity: Hashable {
        case heading(String)
        case sectionFiller(String, Int)
        case album(String, sectionId: String? = nil)
        case placeholder(Int)
        case detail(String)
        /// The filler at this place among the detail's slots.
        case filler(Int)

        var isDetail: Bool {
            if case .detail = self { return true }
            return false
        }
    }

    var id: Identity {
        switch self {
        case .heading(let section): .heading(section.id)
        case .sectionFiller(let sectionId, let index):
            .sectionFiller(sectionId, index)
        case .album(_, let albumId, let sectionId):
            .album(albumId, sectionId: sectionId)
        case .placeholder(let position, _): .placeholder(position)
        case .detail(let albumId): .detail(albumId)
        case .filler(_, let index): .filler(index)
        }
    }
}

/// The card whose album's detail the grid shows: the album, at the list
/// position of the card the person opened.
struct AlbumGridOpenCard: Equatable {
    let albumId: String
    let position: Int
    /// What names the detail's slot: the album it opened for, which stays
    /// the slot's name while another album of the same row takes its place.
    let key: String

    init(albumId: String, position: Int, key: String? = nil) {
        self.albumId = albumId
        self.position = position
        self.key = key ?? albumId
    }
}

/// One sequence of slots for the whole grid, over the list's shape
/// (`AlbumGridShape`). Headings occupy full rows, and each artist starts a
/// new album row. The layout works out only the groups that hold a detail;
/// it reads any other slot from the shape when it is asked for, with the
/// album the list holds at its position, so that making a layout and reading
/// a slot never go over the whole list.
struct AlbumGridLayout: RandomAccessCollection {
    /// A group that holds a detail, with its slots, the details' among them.
    private struct Opened {
        let group: Int
        let cells: AlbumGridCells
        /// The slots the details add to the group.
        let added: Int
    }

    let shape: AlbumGridShape
    /// The cards whose details the slots hold: the open album's, and while
    /// another album's detail closes, that album's.
    let opens: [AlbumGridOpenCard]
    /// The album the list holds at a position, nil where its window holds no
    /// row.
    private let idAt: (Int) -> String?
    /// The groups that hold a detail, in order.
    private let opened: [Opened]
    let endIndex: Int

    init(
        shape: AlbumGridShape,
        idAt: @escaping (Int) -> String?,
        opens: [AlbumGridOpenCard]
    ) {
        self.shape = shape
        self.opens = opens
        self.idAt = idAt
        let groups = Set(
            opens.compactMap { shape.group(ofPosition: $0.position) }
        )
        opened = groups.sorted()
            .map { group in
                let cells = AlbumGridCells(
                    positions: shape.positions(ofGroup: group),
                    columnCount: shape.columnCount,
                    idAt: idAt,
                    opens: opens,
                    sectionId: shape.sectionId(ofGroup: group)
                )
                return Opened(
                    group: group,
                    cells: cells,
                    added: shape.slotCount(ofGroup: group, holding: cells.count)
                        - shape.baseSlotCount(ofGroup: group)
                )
            }
        endIndex = shape.baseSlotCount + opened.reduce(0) { $0 + $1.added }
    }

    /// The layout of a list with these sections, worked out for this layout
    /// alone.
    init(
        totalCount: Int,
        sections: [BridgeLibraryBrowseSection],
        everyCardShowsArtistLine: Bool,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        opens: [AlbumGridOpenCard]
    ) {
        self.init(
            shape: AlbumGridShape(
                totalCount: totalCount,
                sections: sections,
                everyCardShowsArtistLine: everyCardShowsArtistLine,
                columnCount: columnCount
            ),
            idAt: idAt,
            opens: opens
        )
    }

    var startIndex: Int { 0 }

    /// The first slot of group `group`: where the shape starts it, after the
    /// slots the details of the groups before it add.
    private func startSlot(ofGroup group: Int) -> Int {
        shape.baseStartSlot(ofGroup: group)
            + opened.prefix { $0.group < group }.reduce(0) { $0 + $1.added }
    }

    /// The slots before group `group`'s first card: its heading's row.
    private var headingSlots: Int {
        switch shape.groups {
        case .flat: 0
        case .sections: shape.columnCount
        }
    }

    /// The group whose slots include slot `index`.
    private func group(containing index: Int) -> Int {
        var lower = 0
        var upper = shape.groupCount
        while lower + 1 < upper {
            let middle = (lower + upper) / 2
            if startSlot(ofGroup: middle) <= index {
                lower = middle
            }
            else {
                upper = middle
            }
        }
        return lower
    }

    /// The slots of group `group`'s cards and details.
    private func cells(ofGroup group: Int) -> AlbumGridCells {
        opened.first { $0.group == group }?.cells
            ?? AlbumGridCells(
                positions: shape.positions(ofGroup: group),
                columnCount: shape.columnCount,
                idAt: idAt,
                opens: [],
                sectionId: shape.sectionId(ofGroup: group)
            )
    }

    /// The index of the slot that shows `slot`, nil when no slot does.
    func index(of slot: AlbumGridSlot) -> Int? {
        switch slot {
        case .position(let position, let sectionId):
            guard let group = shape.group(ofPosition: position),
                shape.sectionId(ofGroup: group) == sectionId,
                let local = cells(ofGroup: group).index(ofPosition: position)
            else { return nil }
            return startSlot(ofGroup: group) + headingSlots + local
        case .detail(let albumId):
            for group in opened {
                if let local = group.cells.detailIndex(of: albumId) {
                    return startSlot(ofGroup: group.group) + headingSlots
                        + local
                }
            }
            return nil
        }
    }

    /// The index of the slot that shows what `cell` shows, nil when no slot
    /// does: the card or placeholder at the same list position and section,
    /// the heading of the same section, or the detail for the same album.
    func index(showing cell: AlbumGridCell) -> Int? {
        switch cell {
        case .album(let position, _, let sectionId),
            .placeholder(let position, let sectionId):
            return index(of: .position(position, sectionId: sectionId))
        case .detail(let albumId):
            return index(of: .detail(albumId: albumId))
        case .heading(let section):
            guard case .sections(let groups) = shape.groups,
                let group = groups.groupOfSection[section.id]
            else { return nil }
            return startSlot(ofGroup: group)
        case .filler, .sectionFiller:
            return nil
        }
    }

    /// The slot of each detail the slots hold, with its key, in order.
    var details: [(slot: Int, key: String)] {
        opened.flatMap { group in
            let start = startSlot(ofGroup: group.group) + headingSlots
            return group.cells.details.map { (start + $0.index, $0.key) }
        }
    }

    /// The key of the detail in slot `index`, nil when the slot is no detail.
    func detailKey(atSlot index: Int) -> String? {
        let group = group(containing: index)
        guard let opened = opened.first(where: { $0.group == group }) else {
            return nil
        }
        return opened.cells.detailKey(
            at: index - startSlot(ofGroup: group) - headingSlots
        )
    }

    /// Whether the card in slot `index` shows an artist line, as core says,
    /// whether or not its album has loaded: every card of the flat grid, and
    /// in a group the card's entry in its section. False for a slot that is
    /// no card.
    func showsArtistLine(atSlot index: Int) -> Bool {
        let position: Int
        switch self[index] {
        case .album(let at, _, _), .placeholder(let at, _):
            position = at
        case .heading, .sectionFiller, .detail, .filler:
            return false
        }
        switch shape.groups {
        case .flat(let everyCardShowsArtistLine):
            return everyCardShowsArtistLine
        case .sections(let groups):
            let section = groups.sections[group(containing: index)]
            return section.artistLines[position - Int(section.firstPosition)]
        }
    }

    subscript(index: Int) -> AlbumGridCell {
        precondition(index >= startIndex && index < endIndex)
        let group = group(containing: index)
        let local = index - startSlot(ofGroup: group)
        let cells = cells(ofGroup: group)
        guard case .sections(let groups) = shape.groups else {
            return cells[local]
        }
        let section = groups.sections[group]
        let columns = shape.columnCount
        if local == 0 {
            return .heading(section)
        }
        if local < columns || local - columns >= cells.count {
            return .sectionFiller(sectionId: section.id, index: local)
        }
        return cells[local - columns]
    }
}

/// The album grid's slots at one column count: every list position in order,
/// each the album the list holds there, with each open card's detail taking
/// the whole row under the row that holds the card.
struct AlbumGridCells: RandomAccessCollection {
    private struct Expansion {
        let albumId: String
        /// What names the detail's slot.
        let key: String
        /// The list position the detail's slots go before: the end of the
        /// open album's row.
        let insertAt: Int
        /// Fillers completing the open album's row before the detail.
        let leadingFillers: Int
        /// Every slot the detail takes: the leading fillers, the detail, and
        /// the fillers completing the detail's row.
        let count: Int
    }

    private let totalCount: Int
    private let startPosition: Int
    private let sectionId: String?
    /// The album the list holds at a position, nil where its window holds no
    /// row.
    private let idAt: (Int) -> String?
    /// The details these slots hold, from the first row to the last. Two
    /// open cards in one row hold one detail: the later card's.
    private let expansions: [Expansion]

    init(
        totalCount: Int,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        opens: [AlbumGridOpenCard]
    ) {
        self.init(
            positions: 0..<totalCount,
            columnCount: columnCount,
            idAt: idAt,
            opens: opens
        )
    }

    /// The slots of the list's `positions`, with the details of `opens`
    /// whose cards are among them.
    init(
        positions: Range<Int>,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        opens: [AlbumGridOpenCard],
        sectionId: String? = nil
    ) {
        precondition(columnCount > 0, "the grid has at least one column")
        self.totalCount = positions.count
        self.startPosition = positions.lowerBound
        self.sectionId = sectionId
        self.idAt = idAt
        var found: [Expansion] = []
        for open in opens where positions.contains(open.position) {
            let openPosition = open.position - positions.lowerBound
            let insertAt = Swift.min(
                (openPosition / columnCount + 1) * columnCount,
                positions.count
            )
            let leadingFillers =
                (columnCount - insertAt % columnCount) % columnCount
            let expansion = Expansion(
                albumId: open.albumId,
                key: open.key,
                insertAt: insertAt,
                leadingFillers: leadingFillers,
                count: leadingFillers + columnCount
            )
            // The later card of a row takes the row's detail.
            if let same = found.firstIndex(where: { $0.insertAt == insertAt }) {
                // The detail stays the slot it was: it shows the new album.
                found[same] = Expansion(
                    albumId: expansion.albumId,
                    key: found[same].key,
                    insertAt: insertAt,
                    leadingFillers: leadingFillers,
                    count: expansion.count
                )
            }
            else {
                found.append(expansion)
            }
        }
        expansions = found.sorted { $0.insertAt < $1.insertAt }
    }

    var startIndex: Int { 0 }

    var endIndex: Int {
        totalCount + expansions.reduce(0) { $0 + $1.count }
    }

    /// The index of the slot showing list position `position`, nil when
    /// these slots hold no such position.
    func index(ofPosition position: Int) -> Int? {
        let local = position - startPosition
        guard local >= 0, local < totalCount else { return nil }
        return local
            + expansions.filter { local >= $0.insertAt }
            .reduce(0) { $0 + $1.count }
    }

    /// The index of the detail that shows the album `albumId`, when these
    /// slots hold it.
    func detailIndex(of albumId: String) -> Int? {
        var before = 0
        for expansion in expansions {
            if expansion.albumId == albumId {
                return before + expansion.insertAt + expansion.leadingFillers
            }
            before += expansion.count
        }
        return nil
    }

    /// The index of each detail these slots hold, with its key, in order.
    var details: [(index: Int, key: String)] {
        var before = 0
        return expansions.map { expansion in
            defer { before += expansion.count }
            return (
                before + expansion.insertAt + expansion.leadingFillers,
                expansion.key
            )
        }
    }

    /// The key of the detail in slot `index`, when it is one.
    func detailKey(at index: Int) -> String? {
        var before = 0
        for expansion in expansions {
            if index == before + expansion.insertAt + expansion.leadingFillers {
                return expansion.key
            }
            before += expansion.count
        }
        return nil
    }

    subscript(index: Int) -> AlbumGridCell {
        var before = 0
        for expansion in expansions {
            let start = expansion.insertAt + before
            if index < start {
                break
            }
            if index < start + expansion.count {
                let slot = index - start
                return slot == expansion.leadingFillers
                    ? .detail(albumId: expansion.albumId)
                    : .filler(albumId: expansion.albumId, index: slot)
            }
            before += expansion.count
        }
        return cell(forPosition: startPosition + index - before)
    }

    /// The slot showing list position `position`.
    func cell(forPosition position: Int) -> AlbumGridCell {
        idAt(position)
            .map {
                .album(position: position, albumId: $0, sectionId: sectionId)
            }
            ?? .placeholder(position: position, sectionId: sectionId)
    }
}
