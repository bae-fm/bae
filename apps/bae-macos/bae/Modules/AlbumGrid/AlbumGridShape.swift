import BaeKit
import Foundation

/// How the grid groups the list's cards, as the person chose: in one flat
/// group, or under each artist's section as core sent the sections.
enum AlbumGridGrouping {
    /// One group of every card, where every card shows an artist line or
    /// none does, as the list's count says.
    case flat(everyCardShowsArtistLine: Bool)
    /// A group for each artist's section; none until the sections arrive.
    case byArtist([BridgeLibraryBrowseSection])
}

/// The album grid's slots and rows at one column count before any detail
/// opens: the groups its slots fall in, the row each group starts at, and
/// which card rows show an artist line. The grid works it out once for each
/// list and column count (`AlbumGridShapes`), so that a layout pass, a frame
/// of a motion and a scroll read it without going over the whole list.
///
/// Rows of the flat grid are alike: every card row shows an artist line, or
/// none does, and a row's place is arithmetic. Grouped by artist, each group
/// is its heading's row and its cards' rows, and a card row shows an artist
/// line when any of its cards does, so the shape keeps, for each card row,
/// how many card rows before it show one.
struct AlbumGridShape {
    /// What the slots are: one flat group of every position, or a group for
    /// each artist's section.
    enum Groups {
        case flat(everyCardShowsArtistLine: Bool)
        case sections(Sections)
    }

    /// The artists' groups, in the list's order.
    struct Sections {
        let sections: [BridgeLibraryBrowseSection]
        /// The row each group's heading stands in, and one past the last
        /// group's last row: a group's rows are its heading's and then its
        /// cards'.
        let firstRows: [Int]
        /// How many card rows, counted across every group, show an artist
        /// line before each card row, and one past the last.
        let artistLineRowsBefore: [Int32]
        /// The group of each section, by its id.
        let groupOfSection: [String: Int]
    }

    let columnCount: Int
    let totalCount: Int
    let groups: Groups

    init(totalCount: Int, grouping: AlbumGridGrouping, columnCount: Int) {
        self.columnCount = columnCount
        self.totalCount = totalCount
        let sections: [BridgeLibraryBrowseSection]
        switch grouping {
        case .flat(let everyCardShowsArtistLine):
            groups = .flat(everyCardShowsArtistLine: everyCardShowsArtistLine)
            return
        case .byArtist(let byArtist):
            sections = byArtist
        }
        var firstRows: [Int] = []
        firstRows.reserveCapacity(sections.count + 1)
        var artistLineRowsBefore: [Int32] = [0]
        var groupOfSection: [String: Int] = [:]
        groupOfSection.reserveCapacity(sections.count)
        var row = 0
        var artistLineRows: Int32 = 0
        for (group, section) in sections.enumerated() {
            firstRows.append(row)
            groupOfSection[section.id] = group
            let count = Int(section.albumCount)
            var start = 0
            while start < count {
                let end = Swift.min(start + columnCount, count)
                if section.artistLines[start..<end].contains(true) {
                    artistLineRows += 1
                }
                artistLineRowsBefore.append(artistLineRows)
                start = end
            }
            row += 1 + Self.rowCount(of: count, columns: columnCount)
        }
        firstRows.append(row)
        groups = .sections(
            Sections(
                sections: sections,
                firstRows: firstRows,
                artistLineRowsBefore: artistLineRowsBefore,
                groupOfSection: groupOfSection
            )
        )
    }

    /// The rows `count` slots fill, `columns` to a row.
    static func rowCount(of count: Int, columns: Int) -> Int {
        (count + columns - 1) / columns
    }

    /// Whether the shape is the one of these inputs: what it was worked out
    /// from. The sections are the list's own array, which compares at once
    /// while the list keeps it.
    func isShape(
        totalCount: Int,
        grouping: AlbumGridGrouping,
        columnCount: Int
    ) -> Bool {
        guard self.totalCount == totalCount, self.columnCount == columnCount
        else { return false }
        switch (groups, grouping) {
        case (.flat(let every), .flat(let everyCardShowsArtistLine)):
            return every == everyCardShowsArtistLine
        case (.sections(let groups), .byArtist(let sections)):
            return groups.sections == sections
        case (.flat, .byArtist), (.sections, .flat):
            return false
        }
    }

    /// The groups' count: one for the flat grid.
    var groupCount: Int {
        switch groups {
        case .flat: 1
        case .sections(let groups): groups.sections.count
        }
    }

    /// The rows before any detail opens.
    var rowCount: Int {
        switch groups {
        case .flat:
            Self.rowCount(of: totalCount, columns: columnCount)
        case .sections(let groups):
            groups.firstRows.last ?? 0
        }
    }

    /// How many of the rows before row `row`, before any detail opens, are
    /// artist headings.
    func headingRows(before row: Int) -> Int {
        guard case .sections(let groups) = groups else { return 0 }
        return groups.firstRows.indices.partitionPoint {
            groups.firstRows[$0] < row
        }
    }

    /// How many of the first `cardRows` card rows show an artist line.
    func artistLineRows(amongFirst cardRows: Int) -> Int {
        switch groups {
        case .flat(let every):
            every ? cardRows : 0
        case .sections(let groups):
            Int(groups.artistLineRowsBefore[cardRows])
        }
    }
}

extension AlbumGridShape {
    /// The list positions of group `group`'s cards.
    func positions(ofGroup group: Int) -> Range<Int> {
        switch groups {
        case .flat:
            return 0..<totalCount
        case .sections(let groups):
            let section = groups.sections[group]
            let first = Int(section.firstPosition)
            return first..<(first + Int(section.albumCount))
        }
    }

    /// The id of group `group`'s section; none for the flat grid.
    func sectionId(ofGroup group: Int) -> String? {
        guard case .sections(let groups) = groups else { return nil }
        return groups.sections[group].id
    }

    /// The group whose cards include list position `position`.
    func group(ofPosition position: Int) -> Int? {
        switch groups {
        case .flat:
            return (0..<totalCount).contains(position) ? 0 : nil
        case .sections(let groups):
            return groups.sections.group(ofPosition: position)
        }
    }

    /// Every slot before any detail opens.
    var baseSlotCount: Int {
        switch groups {
        case .flat: totalCount
        case .sections: rowCount * columnCount
        }
    }

    /// The first slot of group `group` before any detail opens.
    func baseStartSlot(ofGroup group: Int) -> Int {
        switch groups {
        case .flat: 0
        case .sections(let groups): groups.firstRows[group] * columnCount
        }
    }

    /// Group `group`'s slots before any detail opens.
    func baseSlotCount(ofGroup group: Int) -> Int {
        switch groups {
        case .flat:
            return totalCount
        case .sections(let groups):
            return (groups.firstRows[group + 1] - groups.firstRows[group])
                * columnCount
        }
    }

    /// A group's slots when its cards and details take `cells` slots: an
    /// artist's group is its heading's row and whole rows of cards.
    func slotCount(holding cells: Int) -> Int {
        switch groups {
        case .flat:
            return cells
        case .sections:
            return columnCount
                + Self.rowCount(of: cells, columns: columnCount) * columnCount
        }
    }
}

extension AlbumGridShape: Equatable {
    /// Shapes of the same inputs are the same shape: what the rest of the
    /// shape holds follows from them.
    static func == (lhs: AlbumGridShape, rhs: AlbumGridShape) -> Bool {
        let grouping: AlbumGridGrouping
        switch lhs.groups {
        case .flat(let every):
            grouping = .flat(everyCardShowsArtistLine: every)
        case .sections(let groups):
            grouping = .byArtist(groups.sections)
        }
        return rhs.isShape(
            totalCount: lhs.totalCount,
            grouping: grouping,
            columnCount: lhs.columnCount
        )
    }
}

/// The shape of the list the grid draws, worked out again only when the
/// list's count, its sections or the column count change.
@MainActor
final class AlbumGridShapes {
    private var last: AlbumGridShape?

    func shape(
        totalCount: Int,
        grouping: AlbumGridGrouping,
        columnCount: Int
    ) -> AlbumGridShape {
        if let last,
            last.isShape(
                totalCount: totalCount,
                grouping: grouping,
                columnCount: columnCount
            )
        {
            return last
        }
        let shape = AlbumGridShape(
            totalCount: totalCount,
            grouping: grouping,
            columnCount: columnCount
        )
        last = shape
        return shape
    }
}

extension [BridgeLibraryBrowseSection] {
    /// The index of the section whose cards include list position `position`,
    /// among sections in the list's order; nil when none of them does.
    func group(ofPosition position: Int) -> Int? {
        let begun = indices.partitionPoint {
            Int(self[$0].firstPosition) <= position
        }
        guard begun > 0 else { return nil }
        let section = self[begun - 1]
        return position < Int(section.firstPosition + section.albumCount)
            ? begun - 1 : nil
    }
}

extension Range<Int> {
    /// The first index of the range where `isBefore` no longer holds, or its
    /// upper bound when it holds throughout; `isBefore` holds for a leading
    /// run of the range.
    func partitionPoint(_ isBefore: (Int) -> Bool) -> Int {
        var lower = lowerBound
        var upper = upperBound
        while lower < upper {
            let middle = (lower + upper) / 2
            if isBefore(middle) {
                lower = middle + 1
            }
            else {
                upper = middle
            }
        }
        return lower
    }
}
