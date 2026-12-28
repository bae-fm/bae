import BaeKit
import BaeKitServices

/// The rows of one section of a person's page, read live from core: tiles
/// for the albums of the Albums and role sections, rows for the works and
/// for the people of Members and Member of. Albums and works list the
/// library's first, then what the catalogs list beyond them.
@MainActor
enum PersonSectionList {
    case albums(PaginatedList<BridgeListedAlbum>)
    case works(PaginatedList<BridgeListedWork>)
    case members(PaginatedList<BridgePersonMember>)

    /// The list of `kind`'s rows on the page of `personId`.
    init(
        reads: PersonReads,
        personId: String,
        kind: BridgePersonSectionKind,
        onError: @escaping (any Error) -> Void
    ) {
        self =
            switch kind.source {
            case .catalogued(.works):
                .works(
                    PaginatedList(
                        queries: reads.listedWorks(personId),
                        onError: onError
                    )
                )
            case .catalogued(let section):
                .albums(
                    PaginatedList(
                        queries: reads.listedAlbums(personId, section),
                        onError: onError
                    )
                )
            case .membership(let section):
                .members(
                    PaginatedList(
                        queries: reads.members(personId, section),
                        onError: onError
                    )
                )
            }
    }

    /// Open the count and window reads for this section.
    func startInitialLoad() {
        switch self {
        case .albums(let list): list.startInitialLoad()
        case .works(let list): list.startInitialLoad()
        case .members(let list): list.startInitialLoad()
        }
    }

    /// Whether the count and window can move to the full section.
    var hasLiveCount: Bool {
        switch self {
        case .albums(let list): list.hasLiveCount
        case .works(let list): list.hasLiveCount
        case .members(let list): list.hasLiveCount
        }
    }

    /// Wait for the count that sizes the full section.
    func waitForCount() async {
        switch self {
        case .albums(let list): await list.waitForCount()
        case .works(let list): await list.waitForCount()
        case .members(let list): await list.waitForCount()
        }
    }

    func cancel() {
        switch self {
        case .albums(let list): list.cancel()
        case .works(let list): list.cancel()
        case .members(let list): list.cancel()
        }
    }

    var initialLoadError: DisplayError? {
        switch self {
        case .albums(let list): list.initialLoadError
        case .works(let list): list.initialLoadError
        case .members(let list): list.initialLoadError
        }
    }
}
