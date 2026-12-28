import BaeBridge
import BaeKit

public typealias ArtistList = PaginatedList<BridgeArtistSummary>

public typealias ComposerList = PaginatedList<BridgeComposerSummary>

/// History's paginated list; each row draws the play History's query
/// returned at its position.
public typealias HistoryList = PaginatedList<BridgeHistoryPlay>

/// The storage manager's paginated list; each row draws the
/// `BridgeStorageRow` (a release and its album) the manager's query returned
/// at its position.
public typealias StorageList = PaginatedList<BridgeStorageRow>

extension PaginatedList where Row == BridgeStorageRow {
    /// The total size of the files of the releases the list holds, by its
    /// count's last answer; `nil` until the list's count answers.
    public var totalSize: UInt64? {
        storageCount?.totalSize
    }

    /// Whether the search text narrows the list, by its count's last answer;
    /// `nil` until the list's count answers.
    public var searching: Bool? {
        storageCount?.searching
    }

    /// What the list's count carries beside its rows: the total size and
    /// whether a search narrows it; `nil` until the count answers. The list's
    /// count read refuses a count without them (`BridgeListQueries`).
    private var storageCount: (totalSize: UInt64, searching: Bool)? {
        guard
            case .storage(let totalSize, let searching)? = count?.transferExtra
        else { return nil }
        return (totalSize, searching)
    }
}
