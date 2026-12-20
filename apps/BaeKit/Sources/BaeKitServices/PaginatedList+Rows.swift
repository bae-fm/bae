import BaeBridge
import BaeKit

/// The library grid's list, including the credits to show in each artist group.
public typealias AlbumList = PaginatedList<BridgeAlbumAppearance>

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

    /// What the list's count carries beside its rows, which for the Storage
    /// Manager's list is always the total size and whether a search narrows
    /// it.
    private var storageCount: (totalSize: UInt64, searching: Bool)? {
        guard let count else { return nil }
        guard case .storage(let totalSize, let searching)? = count.transferExtra
        else {
            preconditionFailure(
                "the Storage Manager's list count carried \(count)"
            )
        }
        return (totalSize, searching)
    }
}
