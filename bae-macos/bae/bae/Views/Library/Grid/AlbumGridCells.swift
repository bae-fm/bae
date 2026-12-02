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

/// One sequence of slots for the whole grid. Headings occupy full rows,
/// and each artist starts a new album row. Only section boundaries are held;
/// each album slot reads the album at its position as it is requested.
struct AlbumGridLayout: RandomAccessCollection {
    /// What a group of slots is: an artist's section, whose entries say
    /// which of its cards show an artist line, or the whole flat grid, whose
    /// count says whether they all do.
    private enum Kind {
        case section(BridgeLibraryBrowseSection)
        case flat(everyCardShowsArtistLine: Bool)
    }

    private struct Group {
        let kind: Kind
        let cells: AlbumGridCells
        let slots: Range<Int>

        /// The group's artist heading; none for the flat grid.
        var heading: BridgeLibraryBrowseSection? {
            guard case .section(let section) = kind else { return nil }
            return section
        }
    }

    private let groups: [Group]
    private let columnCount: Int
    /// The cards whose details the slots hold: the open album's, and while
    /// another album's detail closes, that album's.
    let opens: [AlbumGridOpenCard]

    init(
        totalCount: Int,
        sections: [BridgeLibraryBrowseSection],
        everyCardShowsArtistLine: Bool,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        open: AlbumGridOpenCard?
    ) {
        self.init(
            totalCount: totalCount,
            sections: sections,
            everyCardShowsArtistLine: everyCardShowsArtistLine,
            columnCount: columnCount,
            idAt: idAt,
            opens: open.map { [$0] } ?? []
        )
    }

    init(
        totalCount: Int,
        sections: [BridgeLibraryBrowseSection],
        everyCardShowsArtistLine: Bool,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        opens: [AlbumGridOpenCard]
    ) {
        self.columnCount = columnCount
        self.opens = opens
        if sections.isEmpty {
            let cells = AlbumGridCells(
                totalCount: totalCount,
                columnCount: columnCount,
                idAt: idAt,
                opens: opens
            )
            groups = [
                Group(
                    kind: .flat(
                        everyCardShowsArtistLine: everyCardShowsArtistLine
                    ),
                    cells: cells,
                    slots: 0..<cells.count
                )
            ]
        }
        else {
            var groups: [Group] = []
            var offset = 0
            for section in sections {
                let cells = AlbumGridCells(
                    positions: Int(
                        section.firstPosition
                    )..<Int(section.firstPosition + section.albumCount),
                    columnCount: columnCount,
                    idAt: idAt,
                    opens: opens,
                    sectionId: section.id
                )
                let count =
                    columnCount
                    + ((cells.count + columnCount - 1) / columnCount)
                    * columnCount
                groups.append(
                    Group(
                        kind: .section(section),
                        cells: cells,
                        slots: offset..<(offset + count)
                    )
                )
                offset += count
            }
            self.groups = groups
        }
    }

    var startIndex: Int { 0 }
    var endIndex: Int { groups.last?.slots.upperBound ?? 0 }

    /// The index of the slot that shows `slot`, nil when no slot does.
    func index(of slot: AlbumGridSlot) -> Int? {
        for group in groups {
            let start =
                group.slots.lowerBound
                + (group.heading == nil ? 0 : columnCount)
            switch slot {
            case .position(let position, let sectionId)
            where sectionId == group.heading?.id:
                if let local = group.cells.index(ofPosition: position) {
                    return start + local
                }
            case .detail(let albumId):
                if let local = group.cells.detailIndex(of: albumId) {
                    return start + local
                }
            case .position:
                continue
            }
        }
        return nil
    }

    /// The row that holds the card at list position `position`, in the group
    /// of the artist `sectionId`, nil when the slots hold no such card.
    func row(ofPosition position: Int, sectionId: String?) -> Int? {
        index(of: .position(position, sectionId: sectionId))
            .map { $0 / columnCount }
    }

    /// The key of the detail in slot `index`, nil when the slot is no detail.
    func detailKey(atSlot index: Int) -> String? {
        let group = group(containing: index)
        let start =
            group.slots.lowerBound + (group.heading == nil ? 0 : columnCount)
        return group.cells.detailKey(at: index - start)
    }

    /// The group whose slots include slot `index`.
    private func group(containing index: Int) -> Group {
        var lower = 0
        var upper = groups.count
        while lower + 1 < upper {
            let middle = (lower + upper) / 2
            if groups[middle].slots.lowerBound <= index {
                lower = middle
            }
            else {
                upper = middle
            }
        }
        return groups[lower]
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
        switch group(containing: index).kind {
        case .flat(let everyCardShowsArtistLine):
            return everyCardShowsArtistLine
        case .section(let section):
            return section.artistLines[position - Int(section.firstPosition)]
        }
    }

    subscript(index: Int) -> AlbumGridCell {
        precondition(index >= startIndex && index < endIndex)
        let group = group(containing: index)
        let local = index - group.slots.lowerBound
        guard let heading = group.heading else { return group.cells[local] }
        if local == 0 {
            return .heading(heading)
        }
        if local < columnCount || local - columnCount >= group.cells.count {
            return .sectionFiller(sectionId: heading.id, index: local)
        }
        return group.cells[local - columnCount]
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
        open: AlbumGridOpenCard?
    ) {
        self.init(
            totalCount: totalCount,
            columnCount: columnCount,
            idAt: idAt,
            opens: open.map { [$0] } ?? []
        )
    }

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
        open: AlbumGridOpenCard?,
        sectionId: String? = nil
    ) {
        self.init(
            positions: positions,
            columnCount: columnCount,
            idAt: idAt,
            opens: open.map { [$0] } ?? [],
            sectionId: sectionId
        )
    }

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
