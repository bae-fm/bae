import BaeKit

/// How the grid groups the list's cards, as the person chose: in one flat
/// group, or under each artist's section as core sent the sections.
enum AlbumGridGrouping: Equatable {
    /// One group of every card, where every card shows an artist line or
    /// none does, as the list's count says.
    case flat(everyCardShowsArtistLine: Bool)
    /// A group for each artist's section; none until the sections arrive.
    case byArtist([BridgeLibraryBrowseSection])
}

/// The list at one column count, as core arranges it in rows, with each
/// artist's group by its id. Making one goes over the whole list, so the grid
/// keeps it (`AlbumGridModels`) while the list's count, its groups and the
/// columns stay.
struct AlbumGridModel {
    let totalCount: Int
    let grouping: AlbumGridGrouping
    let columns: UInt32
    let list: BridgeAlbumGridList
    /// What `list` was made from: its count and its groups.
    let listed: BridgeAlbumGridListed
    /// The group of each section, by its id.
    private let groupOfSection: [String: Int]

    init(
        totalCount: Int,
        grouping: AlbumGridGrouping,
        metrics: BridgeAlbumGridMetrics
    ) {
        self.totalCount = totalCount
        self.grouping = grouping
        self.columns = metrics.columns
        var groups: [String: Int] = [:]
        switch grouping {
        case .flat(let everyCardShowsArtistLine):
            listed = .flat(
                positions: UInt64(totalCount),
                showsArtistLine: everyCardShowsArtistLine
            )
        case .byArtist(let sections):
            groups.reserveCapacity(sections.count)
            for (group, section) in sections.enumerated() {
                groups[section.id] = group
            }
            listed = .grouped(
                groups: sections.map {
                    BridgeAlbumGridListedGroup(
                        firstPosition: $0.firstPosition,
                        albumCount: $0.albumCount,
                        artistLines: $0.artistLines
                    )
                }
            )
        }
        groupOfSection = groups
        list = BridgeAlbumGridList(listed: listed, metrics: metrics)
    }

    /// The artists' sections, none in the flat grid.
    var sections: [BridgeLibraryBrowseSection] {
        guard case .byArtist(let sections) = grouping else { return [] }
        return sections
    }

    /// The group of the section `sectionId`.
    func group(of sectionId: String) -> Int? {
        groupOfSection[sectionId]
    }
}

/// The model of the list the grid draws, made again only when the list's
/// count, its sections or the column count change.
@MainActor
final class AlbumGridModels {
    private var last: AlbumGridModel?

    func model(
        totalCount: Int,
        grouping: AlbumGridGrouping,
        metrics: BridgeAlbumGridMetrics
    ) -> AlbumGridModel {
        // The sections are the list's own array, which compares at once
        // while the list keeps it.
        if let last, last.totalCount == totalCount,
            last.columns == metrics.columns, last.grouping == grouping
        {
            return last
        }
        let model = AlbumGridModel(
            totalCount: totalCount,
            grouping: grouping,
            metrics: metrics
        )
        last = model
        return model
    }
}
