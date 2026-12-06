import BaeKit
import SwiftUI

/// The Albums view: the album grid under the library's sort, flat or grouped
/// by artist, each album's tile opening its page and, grouped, each artist's
/// heading opening the artist; or that the library holds no albums, or why
/// it couldn't be read.
struct AlbumGridContainer: View {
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
    let list: AlbumList

    @Environment(\.openLibraryRoute)
    private var open
    /// The shortest line of tiles drawn, which sizes the list's window.
    @State
    private var rowHeight: CGFloat?

    var body: some View {
        Group {
            if isGrouped {
                LazyVStack(alignment: .leading, spacing: 0, pinnedViews: .sectionHeaders) {
                    ForEach(Array(list.sections.enumerated()), id: \.element.id) { index, section in
                        GroupedSection(section: section) {
                            tiles(positions(of: index), grouped: true)
                        }
                    }
                }
            }
            else {
                IosAlbumGrid {
                    tiles(0..<list.positionCount, grouped: false)
                }
            }
        }
        .fitsWindow(of: list, rowHeight: rowHeight, columns: 2)
    }

    private var isGrouped: Bool {
        guard case .albumGrid(_, let grouped, _)? = list.count?.extra else {
            preconditionFailure("the album grid's count carries the grid's extra")
        }
        return grouped
    }

    /// The grid positions of the albums under the section at `index`: from
    /// its first to the next section's first, or to the list's end.
    private func positions(of index: Int) -> Range<Int> {
        let sections = list.sections
        let start = Int(sections[index].firstPosition)
        let end =
            index + 1 < sections.count
            ? Int(sections[index + 1].firstPosition) : list.positionCount
        return start..<max(start, end)
    }

    private func tiles(_ positions: Range<Int>, grouped: Bool) -> some View {
        ForEach(positions, id: \.self) { position in
            tile(list.row(at: position), grouped: grouped)
                .measuresRow(into: $rowHeight)
                .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                    await list.holdPage(containing: position)
                }
        }
    }

    @ViewBuilder
    private func tile(_ row: BridgeAlbumAppearance?, grouped: Bool) -> some View {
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
    let section: BridgeLibraryBrowseSection
    @ViewBuilder
    let tiles: Tiles

    @Environment(\.openLibraryRoute)
    private var open
    /// The heading's bottom edge and the tiles' top edge in the scroll view.
    @State
    private var headingBottom: CGFloat = 0
    @State
    private var tilesTop: CGFloat = 0

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = SwiftUIWork.did(.gridSection)
        Section {
            IosAlbumGrid {
                tiles
            }
            // The board's grid sits one space lower under the heading,
            // whose own padding the grid's cancels there, and leaves one
            // space above the next artist's heading.
            .padding(.vertical, ThemeSpace.related)
            .onGeometryChange(for: CGFloat.self) {
                $0.frame(in: .scrollView).minY
            } action: {
                tilesTop = $0
            }
        } header: {
            IosArtistGroupHeading(
                name: section.title,
                count: section.countLine.localizedLine,
                picture: section.image.map(ImageContent.libraryImage),
                pinned: tilesTop < headingBottom - 0.5
            ) {
                open(.artist(id: section.id))
            }
            .onGeometryChange(for: CGFloat.self) {
                $0.frame(in: .scrollView).maxY
            } action: {
                headingBottom = $0
            }
        }
    }
}
