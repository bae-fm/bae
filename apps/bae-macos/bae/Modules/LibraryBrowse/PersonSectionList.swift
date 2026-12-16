import BaeKit
import BaeKitServices

/// The rows of one section of a person's page, read live from core: tiles
/// for the albums of the Albums and role sections, rows for the works and
/// for the people of Members and Member of.
@MainActor
enum PersonSectionList {
    case albums(PaginatedList<BridgeAlbumAppearance>)
    case works(PaginatedList<BridgePersonWork>)
    case members(PaginatedList<BridgePersonMember>)

    /// The list of `kind`'s rows on the page of `personId`.
    init(
        reads: PersonReads,
        personId: String,
        kind: BridgePersonSectionKind,
        onError: @escaping (any Error) -> Void
    ) {
        if kind.isWorks {
            self = .works(
                PaginatedList(
                    queries: reads.works(personId),
                    onError: onError
                )
            )
        }
        else if kind.isMembers {
            self = .members(
                PaginatedList(
                    queries: reads.members(personId, kind),
                    onError: onError
                )
            )
        }
        else {
            self = .albums(
                PaginatedList(
                    queries: reads.albums(personId, kind),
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

    /// Whether core has supplied the number of positions in the whole list.
    var hasCount: Bool {
        switch self {
        case .albums(let list): list.count != nil
        case .works(let list): list.count != nil
        case .members(let list): list.count != nil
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
