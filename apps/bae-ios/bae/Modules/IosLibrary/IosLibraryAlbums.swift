import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The Albums view: the album grid under the library's sort, flat or grouped
/// by artist, each album's tile opening its page and, grouped, each artist's
/// heading opening the artist; or that the library holds no albums, or why
/// it couldn't be read.
struct IosLibraryAlbums: View {
    @CountsBody(IosLibraryAlbums.self)
    private var countsBody

    let criteria: [BridgeSortCriterion]
    let groupByArtist: Bool

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        PaginatedListContainer(key: Key(criteria: criteria, grouped: groupByArtist)) {
            AlbumList(
                queries: library.albumList(criteria, groupByArtist),
                onError: { [messages] in messages.show($0) }
            )
        } content: { list in
            LibraryListState(
                list,
                failed: Text("Could not read your library"),
                empty: Text("No albums yet")
            ) {
                AlbumGrid(list: list)
            }
        }
        .countsLayout(countsBody)
    }

    private struct Key: Hashable {
        // periphery:ignore - a list's identity: compared, never read.
        let criteria: [BridgeSortCriterion]
        // periphery:ignore - a list's identity: compared, never read.
        let grouped: Bool
    }
}

/// The album list's tiles, in one run or under their artists' headings, as
/// the list's count says it lays them out.
private struct AlbumGrid: View {
    @CountsBody(AlbumGrid.self)
    private var countsBody

    let list: AlbumList

    /// The shortest line of tiles drawn, which sizes the list's window.
    @State
    private var rows = ShortestRow()

    var body: some View {
        Group {
            if isGrouped {
                LazyVStack(alignment: .leading, spacing: 0, pinnedViews: .sectionHeaders) {
                    ForEach(Array(list.sections.enumerated()), id: \.element.id) { index, section in
                        GroupedSection(section: section) {
                            AlbumTiles(
                                list: list,
                                positions: positions(of: index),
                                grouped: true,
                                rows: rows
                            )
                        }
                    }
                }
            }
            else {
                IosAlbumGrid {
                    AlbumTiles(
                        list: list,
                        positions: 0..<list.stackPositionCount,
                        grouped: false,
                        rows: rows
                    )
                }
            }
        }
        .keptList(list)
        .fitsWindow(of: list, rows: rows, columns: 2)
        .countsLayout(countsBody)
    }

    /// The grid draws once the list's count answered, and the count read
    /// refuses a count without the grid's facts (`BridgeListQueries`).
    private var isGrouped: Bool {
        if case .albumGrid(_, true, _)? = list.count?.albumExtra {
            true
        }
        else {
            false
        }
    }

    /// The grid positions of the albums under the section at `index`: from
    /// its first to the next section's first, or to the list's end.
    private func positions(of index: Int) -> Range<Int> {
        let sections = list.sections
        let start = Int(sections[index].firstPosition)
        let end =
            index + 1 < sections.count
            ? Int(sections[index + 1].firstPosition) : list.stackPositionCount
        return start..<max(start, end)
    }
}

/// The tiles at `positions` of the album grid, each identified by its album,
/// and grouped by its artist too, since an album can be under two artists, so
/// that the scroll view can keep that card's line in place as others come and
/// go above it.
private struct AlbumTiles: View {
    @CountsBody(AlbumTiles.self)
    private var countsBody

    let list: AlbumList
    let positions: Range<Int>
    let grouped: Bool
    let rows: ShortestRow

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        KeptListRows(list: list, positions: positions, items: list.loadedCards) {
            position in
            tile(list.row(at: position))
                .measuresRow(into: rows)
        }
    }

    @ViewBuilder
    private func tile(_ row: BridgeAlbumAppearance?) -> some View {
        if let row {
            IosAlbumTile(
                title: row.album.title,
                line: grouped ? groupedLine(row) : row.displayArtistLine?.text ?? "",
                cover: row.album.cover.map(ImageContent.libraryImage),
                unplayable: row.primaryReleaseUnplayable
            ) {
                open(.album(id: row.album.id))
            }
        }
        else {
            IosAlbumTilePlaceholder()
        }
    }

    /// A grouped tile's line under the album's title: the year, and the
    /// album's other credits when it has any.
    private func groupedLine(_ row: BridgeAlbumAppearance) -> String {
        let year = row.album.year.map { PressingText.year($0) }
        guard let creditedWith = row.displayArtistLine?.text else {
            return year ?? ""
        }
        guard let year else {
            return String(localized: "with \(creditedWith)")
        }
        return String(localized: "\(year) · with \(creditedWith)")
    }
}

/// One artist's heading over that artist's tiles. The heading is pinned while
/// the tiles have scrolled up under its bottom edge.
private struct GroupedSection<Tiles: View>: View {
    @CountsBody(GroupedSection.self)
    private var countsBody

    let section: BridgeLibraryBrowseSection
    @ViewBuilder
    let tiles: Tiles

    @Environment(\.openLibraryRoute)
    private var open
    /// Whether the heading sticks to the top of the scroll view, which is
    /// the one thing of the scroll that the section shows. The scroll's
    /// position itself reaches no SwiftUI view: the transform reads it and
    /// the section's body runs only when the answer changes.
    @State
    private var pinned = false

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        Section {
            IosAlbumGrid {
                tiles
            }
            // The board's grid sits one space lower under the heading,
            // whose own padding the grid's cancels there, and leaves one
            // space above the next artist's heading.
            .padding(.vertical, ThemeSpace.related)
        } header: {
            IosArtistGroupHeading(
                name: section.title,
                picture: section.image.map(ImageContent.libraryImage),
                pinned: pinned
            ) {
                open(.artist(id: section.id))
            }
            // The item keeps the full heading's height whether it is pinned
            // or not, and the scroll view sticks it to its top once the
            // section's top has scrolled past it: the heading is pinned
            // while it sits at the top, or further up, where the section
            // after it pushes it.
            .onGeometryChange(for: Bool.self) {
                $0.frame(in: .scrollView).minY <= 0.5
            } action: {
                pinned = $0
            }
        }
    }
}
