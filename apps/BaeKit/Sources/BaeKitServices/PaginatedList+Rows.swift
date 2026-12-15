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
