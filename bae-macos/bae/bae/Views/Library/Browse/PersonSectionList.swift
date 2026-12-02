import BaeKit

/// The rows of one section of a person's page, read live from core: tiles
/// for the albums of the Albums and role sections, rows for the works and
/// for the people of Members and Member of.
@MainActor
enum PersonSectionList {
    case albums(PaginatedList<BridgeAlbumAppearance>)
    case works(PaginatedList<BridgeComposerDetailRow>)
    case members(PaginatedList<BridgePersonMember>)

    /// The list of `kind`'s rows on the page of `artistId`.
    init(
        reads: PersonPageReads,
        artistId: String,
        kind: BridgePersonSectionKind,
        onError: @escaping (any Error) -> Void
    ) {
        if kind.isWorks {
            self = .works(
                PaginatedList(
                    queries: reads.workQueries(artistId),
                    onError: onError
                )
            )
        }
        else if kind.isMembers {
            self = .members(
                PaginatedList(
                    queries: reads.memberQueries(artistId, kind),
                    onError: onError
                )
            )
        }
        else {
            self = .albums(
                PaginatedList(
                    queries: reads.albumQueries(artistId, kind),
                    onError: onError
                )
            )
        }
    }

    /// Read the list's count and its first rows.
    func loadInitial() async {
        switch self {
        case .albums(let list): await list.loadInitial()
        case .works(let list): await list.loadInitial()
        case .members(let list): await list.loadInitial()
        }
    }

    func cancel() {
        switch self {
        case .albums(let list): list.cancel()
        case .works(let list): list.cancel()
        case .members(let list): list.cancel()
        }
    }

    /// How many rows the list has, which is none until its count answers.
    var positionCount: Int {
        switch self {
        case .albums(let list): list.positionCount
        case .works(let list): list.positionCount
        case .members(let list): list.positionCount
        }
    }
}
