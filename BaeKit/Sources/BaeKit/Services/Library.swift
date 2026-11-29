import Foundation

/// Library reads — album/release lookups, pagination, search,
/// storage-summary listing, prefetching release detail, resolving
/// queue-input ids to flat track-id lists. The read side of bae-library's
/// catalog, narrow to what view layers ask for — plus the library page's
/// own display-preference write (`setLibraryFullWidth`).
public final class Library: Sendable, Observable {
    /// The album list under one sort and grouping: its view and count, each
    /// a live read of its own.
    public let albumList:
        @Sendable (_ sortCriteria: [BridgeSortCriterion], _ groupByArtist: Bool)
            -> BridgeListQueries<BridgeAlbumAppearance>
    /// Where an album's card is in the album list under one sort and
    /// grouping, read live: its card in the group of the artist `sectionId`
    /// when that group holds one, else its first card; nil when the list
    /// shows no card of the album. A new value arrives each time a write
    /// moves the card.
    public let albumPlaceReads:
        @Sendable (
            _ sortCriteria: [BridgeSortCriterion], _ albumId: String,
            _ groupByArtist: Bool, _ sectionId: String?
        )
            -> PulledValues<BridgeAlbumPlace?>
    /// The albums of the album list's cards under one sort and grouping from
    /// the card of `fromAlbumId` to the card of `toAlbumId`, both included,
    /// each once, in the list's order, which core reads: what a shift-click
    /// selects. Each card is its album's card in the group of the artist its
    /// section id names when that group holds one, else its first card.
    public let albumIdsBetween:
        @Sendable (
            _ sortCriteria: [BridgeSortCriterion], _ groupByArtist: Bool,
            _ fromAlbumId: String, _ fromSectionId: String?,
            _ toAlbumId: String, _ toSectionId: String?
        ) async throws -> [String]
    /// The albums of `albumIds` the album list holds, each once, in its order
    /// under one sort and grouping: what an action on the grid's selection
    /// acts on, in that order.
    public let albumsInBrowseOrder:
        @Sendable (
            _ sortCriteria: [BridgeSortCriterion], _ albumIds: [String],
            _ groupByArtist: Bool
        )
            async throws -> [BridgeAlbum]
    /// The composer list under one sort.
    public let composerList:
        @Sendable (_ sortCriteria: [BridgeComposerSortCriterion])
            -> BridgeListQueries<BridgeComposerSummary>
    /// The artist list under one sort.
    public let artistList:
        @Sendable (_ sortCriteria: [BridgeArtistSortCriterion])
            -> BridgeListQueries<BridgeArtistSummary>
    /// One live library search, pointed at each new query in place.
    public let librarySearch: @Sendable () -> LibrarySearch
    /// Open a detail view's live read, pointed at each item it shows in place.
    /// The album page's read names the album and the release chosen on it.
    public let albumDetail:
        @Sendable () -> KeyedDetailQuery<
            BridgeAlbumDetail, BridgeAlbumDetailRequest
        >
    public let releaseDetail: @Sendable () -> DetailQuery<BridgeRelease>
    public let artistDetail: @Sendable () -> DetailQuery<BridgeArtistDetail>
    public let composerDetail: @Sendable () -> DetailQuery<BridgeComposerDetail>
    /// The rows of one composer's page.
    public let composerPageList:
        @Sendable (_ artistId: String)
            -> BridgeListQueries<BridgeComposerDetailRow>
    public let workDetail: @Sendable () -> DetailQuery<BridgeWorkDetail>
    /// Open the live read of every playlist this device holds.
    public let playlists: @Sendable () -> PulledValues<BridgePlaylistListing>
    /// Open the playlist page's live read, pointed at each playlist it shows
    /// in place.
    public let playlistDetail: @Sendable () -> DetailQuery<BridgePlaylistDetail>
    /// One live read of the album grid's multi-selection, pointed at each new
    /// selection in place.
    public let albumSelection: @Sendable () -> AlbumSelectionQuery
    /// Opens the live list of the artists that match an artist picker's
    /// text; each text gets its own list.
    public let artistSearch: ArtistSearchOpener
    /// The Storage Manager list under one sort, filter and search text.
    public let storageList:
        @Sendable (
            _ sort: BridgeStorageSort, _ filter: BridgeStorageFilter,
            _ search: String
        ) -> BridgeListQueries<BridgeStorageRow>
    /// History's plays, newest first: everyone's, or the plays of the person
    /// with the member id given.
    public let historyList:
        @Sendable (_ person: String?) -> BridgeListQueries<BridgeHistoryPlay>
    /// The rows of the releases selected in the Storage Manager list under
    /// one filter and search text that the list holds.
    public let storageSelection:
        @Sendable (_ filter: BridgeStorageFilter, _ search: String)
            -> StorageSelectionQuery
    /// The releases the Storage Manager list under one sort, filter and
    /// search text shows from one release to another, both included: what a
    /// Shift-click selects.
    public let storageIdsBetween:
        @Sendable (
            _ sort: BridgeStorageSort, _ filter: BridgeStorageFilter,
            _ search: String, _ from: String, _ to: String
        ) async throws -> [String]
    /// Every release the Storage Manager list under one filter and search
    /// text shows: what Select All selects.
    public let storageIds:
        @Sendable (_ filter: BridgeStorageFilter, _ search: String)
            async throws -> [String]
    /// The transfer queues holding work, as the Storage Manager shows them.
    public let storageQueues: @Sendable () -> PulledValues<BridgeStorageQueues>
    /// Open the Storage Manager inspector's live read of the release it
    /// shows: its files beside their uploads and its entry in each transfer
    /// queue, read in core.
    public let storageInspector:
        @Sendable () -> DetailQuery<BridgeStorageInspector>
    /// Open the Storage Manager inspector's live read of one release file,
    /// which the inspector's file details show. The caller sets the file's
    /// id.
    public let storageFile: @Sendable () -> DetailQuery<BridgeFile>
    /// Open the Storage sheet's live read of a release's files, in the order
    /// its file table sorts by, read in core.
    public let releaseFiles: @Sendable () -> ReleaseFilesQuery
    public let resolveToTrackIds:
        @Sendable (_ ids: [String]) async throws -> [String]
    /// Whether the library page spans the window's full width instead of
    /// centering its content in a width-capped column. The write's config
    /// config subscription re-renders the page through `ConfigStore`.
    public let setLibraryFullWidth:
        @Sendable (_ enabled: Bool) async throws -> Void
    /// The writes that make a playlist and change one.
    public let playlistWrites: PlaylistWrites
    /// The tracks from the anchor to the target, both included, in the order
    /// their release lists them, which core reads: what a shift-click picks.
    public let trackIdsBetween:
        @Sendable (_ anchorId: String, _ targetId: String) async throws
            -> [String]
    /// Give an album or a track of this device's person these stars, or clear
    /// their rating with none.
    public let setRating:
        @Sendable (_ target: BridgeRatingTarget, _ stars: BridgeStars?)
            async throws -> Void
    /// Turn this device's person's heart on an album or a track on or off.
    public let setHearted:
        @Sendable (_ target: BridgeRatingTarget, _ hearted: Bool)
            async throws -> Void

    public init(
        albumList:
            @escaping @Sendable ([BridgeSortCriterion], Bool)
            -> BridgeListQueries<BridgeAlbumAppearance> = { _, _ in
                fatalError("Library album list is not installed")
            },
        albumPlaceReads:
            @escaping @Sendable ([BridgeSortCriterion], String, Bool, String?)
            -> PulledValues<BridgeAlbumPlace?> = { _, _, _, _ in
                fatalError("Library album place reads are not installed")
            },
        albumIdsBetween:
            @escaping @Sendable (
                [BridgeSortCriterion], Bool, String, String?, String, String?
            ) async throws -> [String] = { _, _, _, _, _, _ in
                throw StubError.notImplemented
            },
        albumsInBrowseOrder:
            @escaping @Sendable ([BridgeSortCriterion], [String], Bool)
            async throws
            -> [BridgeAlbum] = { _, _, _ in throw StubError.notImplemented },
        composerList:
            @escaping @Sendable ([BridgeComposerSortCriterion])
            -> BridgeListQueries<BridgeComposerSummary> = { _ in
                fatalError("Library composer list is not installed")
            },
        artistList:
            @escaping @Sendable ([BridgeArtistSortCriterion])
            -> BridgeListQueries<BridgeArtistSummary> = { _ in
                fatalError("Library artist list is not installed")
            },
        librarySearch: @escaping @Sendable () -> LibrarySearch = {
            fatalError("Library search is not installed")
        },
        albumDetail:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeAlbumDetail, BridgeAlbumDetailRequest
            > = {
                fatalError("Library album detail is not installed")
            },
        releaseDetail: @escaping @Sendable () -> DetailQuery<BridgeRelease> = {
            fatalError("Library release detail is not installed")
        },
        artistDetail:
            @escaping @Sendable () -> DetailQuery<BridgeArtistDetail> = {
                fatalError("Library artist detail is not installed")
            },
        composerDetail:
            @escaping @Sendable () -> DetailQuery<BridgeComposerDetail> = {
                fatalError("Library composer detail is not installed")
            },
        composerPageList:
            @escaping @Sendable (String)
            -> BridgeListQueries<BridgeComposerDetailRow> = { _ in
                fatalError("Library composer page list is not installed")
            },
        workDetail: @escaping @Sendable () -> DetailQuery<BridgeWorkDetail> = {
            fatalError("Library work detail is not installed")
        },
        playlists:
            @escaping @Sendable () -> PulledValues<BridgePlaylistListing> = {
                fatalError("Library playlists are not installed")
            },
        playlistDetail:
            @escaping @Sendable () -> DetailQuery<BridgePlaylistDetail> = {
                fatalError("Library playlist detail is not installed")
            },
        albumSelection: @escaping @Sendable () -> AlbumSelectionQuery = {
            fatalError("Library album selection is not installed")
        },
        artistSearch: @escaping ArtistSearchOpener = { _ in
            fatalError("Library artist search is not installed")
        },
        storageList:
            @escaping @Sendable (
                BridgeStorageSort, BridgeStorageFilter, String
            ) -> BridgeListQueries<BridgeStorageRow> = { _, _, _ in
                fatalError("Library storage list is not installed")
            },
        historyList:
            @escaping @Sendable (String?) -> BridgeListQueries<
                BridgeHistoryPlay
            > = { _ in fatalError("Library history list is not installed") },
        storageSelection:
            @escaping @Sendable (BridgeStorageFilter, String)
            -> StorageSelectionQuery = { _, _ in
                fatalError("Library storage selection is not installed")
            },
        storageIdsBetween:
            @escaping @Sendable (
                BridgeStorageSort, BridgeStorageFilter, String, String, String
            ) async throws -> [String] = { _, _, _, _, _ in
                throw StubError.notImplemented
            },
        storageIds:
            @escaping @Sendable (BridgeStorageFilter, String) async throws
            -> [String] = { _, _ in throw StubError.notImplemented },
        storageQueues:
            @escaping @Sendable () -> PulledValues<BridgeStorageQueues> = {
                fatalError("Library storage queues are not installed")
            },
        storageInspector:
            @escaping @Sendable () -> DetailQuery<BridgeStorageInspector> = {
                fatalError("Library storage inspector is not installed")
            },
        storageFile: @escaping @Sendable () -> DetailQuery<BridgeFile> = {
            fatalError("Library storage file is not installed")
        },
        releaseFiles: @escaping @Sendable () -> ReleaseFilesQuery = {
            fatalError("Library release files are not installed")
        },
        resolveToTrackIds:
            @escaping @Sendable ([String]) async throws -> [String] = {
                _ in throw StubError.notImplemented
            },
        setLibraryFullWidth: @escaping @Sendable (Bool) async throws -> Void = {
            _ in throw StubError.notImplemented
        },
        playlistWrites: PlaylistWrites = PlaylistWrites(),
        trackIdsBetween:
            @escaping @Sendable (String, String) async throws -> [String] = {
                _,
                _ in throw StubError.notImplemented
            },
        setRating:
            @escaping @Sendable (BridgeRatingTarget, BridgeStars?) async throws
            -> Void = { _, _ in throw StubError.notImplemented },
        setHearted:
            @escaping @Sendable (BridgeRatingTarget, Bool) async throws
            -> Void = { _, _ in throw StubError.notImplemented }
    ) {
        self.albumList = albumList
        self.albumPlaceReads = albumPlaceReads
        self.albumIdsBetween = albumIdsBetween
        self.albumsInBrowseOrder = albumsInBrowseOrder
        self.composerList = composerList
        self.artistList = artistList
        self.librarySearch = librarySearch
        self.albumDetail = albumDetail
        self.releaseDetail = releaseDetail
        self.artistDetail = artistDetail
        self.composerDetail = composerDetail
        self.composerPageList = composerPageList
        self.workDetail = workDetail
        self.playlists = playlists
        self.playlistDetail = playlistDetail
        self.albumSelection = albumSelection
        self.artistSearch = artistSearch
        self.storageList = storageList
        self.historyList = historyList
        self.storageSelection = storageSelection
        self.storageIdsBetween = storageIdsBetween
        self.storageIds = storageIds
        self.storageQueues = storageQueues
        self.storageInspector = storageInspector
        self.storageFile = storageFile
        self.releaseFiles = releaseFiles
        self.resolveToTrackIds = resolveToTrackIds
        self.setLibraryFullWidth = setLibraryFullWidth
        self.playlistWrites = playlistWrites
        self.trackIdsBetween = trackIdsBetween
        self.setRating = setRating
        self.setHearted = setHearted
    }

    #if DEBUG
        // periphery:ignore
        public static func stub() -> Library { Library() }
    #endif
}

extension Library {
    // The desktop import surfaces reach the import service through `Importer`,
    // not here; this `handle`-wiring convenience initializer covers the reads
    // every app's library makes. The Storage Manager inspector's and the
    // release file table's reads are the desktop's alone.
    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            albumList: Self.albumList(handle),
            albumPlaceReads: Self.albumPlaceReads(handle),
            albumIdsBetween: Self.albumIdsBetween(handle),
            albumsInBrowseOrder: Self.albumsInBrowseOrder(handle),
            composerList: Self.composerList(handle),
            artistList: Self.artistList(handle),
            librarySearch: {
                LibrarySearch(handle.subscribeLibrarySearch())
            },
            albumDetail: Self.albumDetail(handle),
            releaseDetail: { DetailQuery(handle.subscribeReleaseDetail()) },
            artistDetail: { DetailQuery(handle.subscribeArtistDetail()) },
            composerDetail: {
                DetailQuery(handle.subscribeComposerDetail())
            },
            composerPageList: Self.composerPageList(handle),
            workDetail: { DetailQuery(handle.subscribeWorkDetail()) },
            playlists: Self.playlists(handle),
            playlistDetail: Self.playlistDetail(handle),
            albumSelection: {
                AlbumSelectionQuery(handle.subscribeAlbumSelection())
            },
            artistSearch: Self.artistSearch(handle),
            storageList: Self.storageList(handle),
            historyList: Self.historyList(handle),
            storageSelection: {
                StorageSelectionQuery(
                    handle.subscribeStorageSelection(
                        filter: $0,
                        search: $1
                    )
                )
            },
            storageIdsBetween: Self.storageIdsBetween(handle),
            storageIds: Self.storageIds(handle),
            storageQueues: {
                PulledValues(handle.subscribeStorageQueues())
            },
            storageInspector: Self.storageInspector(handle),
            storageFile: Self.storageFile(handle),
            releaseFiles: Self.releaseFiles(handle),
            resolveToTrackIds: Self.resolveToTrackIds(handle),
            setLibraryFullWidth: {
                try await handle.setLibraryFullWidth(enabled: $0)
            },
            playlistWrites: .live(handle),
            trackIdsBetween: Self.trackIdsBetween(handle),
            setRating: {
                try await handle.setRating(target: $0, stars: $1)
            },
            setHearted: {
                try await handle.setHearted(target: $0, hearted: $1)
            }
        )
    }

    /// The track ids of albums, releases and tracks, resolved through
    /// `handle`.
    private static func resolveToTrackIds(
        _ handle: any AppHandleProtocol
    ) -> @Sendable ([String]) async throws -> [String] {
        { try await handle.resolveToTrackIds(ids: $0) }
    }

    /// The releases a Storage Manager list shows between two releases,
    /// read through `handle`.
    private static func storageIdsBetween(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable (
            BridgeStorageSort, BridgeStorageFilter, String, String, String
        ) async throws -> [String]
    {
        {
            try await handle.storageIdsBetween(
                sort: $0,
                filter: $1,
                search: $2,
                from: $3,
                to: $4
            )
        }
    }

    /// Every release a Storage Manager list shows, read through `handle`.
    private static func storageIds(
        _ handle: any AppHandleProtocol
    ) -> @Sendable (BridgeStorageFilter, String) async throws -> [String] {
        { try await handle.storageIds(filter: $0, search: $1) }
    }

    /// Where an album's card is in the album list, read live through
    /// `handle`.
    private static func albumPlaceReads(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeSortCriterion], String, Bool, String?)
        -> PulledValues<BridgeAlbumPlace?>
    {
        {
            PulledValues(
                handle.subscribeAlbumPlace(
                    sortCriteria: $0,
                    albumId: $1,
                    groupByArtist: $2,
                    sectionId: $3
                )
            )
        }
    }

    /// The albums of the album list's cards between two cards, read
    /// through `handle`.
    private static func albumIdsBetween(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable (
            [BridgeSortCriterion], Bool, String, String?, String, String?
        ) async throws -> [String]
    {
        {
            try await handle.albumIdsBetween(
                sortCriteria: $0,
                groupByArtist: $1,
                fromAlbumId: $2,
                fromSectionId: $3,
                toAlbumId: $4,
                toSectionId: $5
            )
        }
    }

    /// The album list's albums of a selection in its order, read through
    /// `handle`.
    private static func albumsInBrowseOrder(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeSortCriterion], [String], Bool) async throws
        -> [BridgeAlbum]
    {
        {
            try await handle.albumsInBrowseOrder(
                sortCriteria: $0,
                albumIds: $1,
                groupByArtist: $2
            )
        }
    }

    /// Every playlist this device holds, read through `handle`.
    private static func playlists(
        _ handle: any AppHandleProtocol
    ) -> @Sendable () -> PulledValues<BridgePlaylistListing> {
        { PulledValues(handle.subscribePlaylists()) }
    }

    /// The album page's read through `handle`, which the page sets to the
    /// album and the release chosen on it.
    private static func albumDetail(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable () -> KeyedDetailQuery<
            BridgeAlbumDetail, BridgeAlbumDetailRequest
        >
    {
        { KeyedDetailQuery(handle.subscribeAlbumDetail()) }
    }

    /// The playlist page's read through `handle`.
    private static func playlistDetail(
        _ handle: any AppHandleProtocol
    ) -> @Sendable () -> DetailQuery<BridgePlaylistDetail> {
        { DetailQuery(handle.subscribePlaylistDetail()) }
    }

    /// Read the tracks from an anchor to a target through `handle`.
    private static func trackIdsBetween(
        _ handle: any AppHandleProtocol
    ) -> @Sendable (String, String) async throws -> [String] {
        { try await handle.trackIdsBetween(anchorId: $0, targetId: $1) }
    }

    /// The album list read through `handle`, under each sort and grouping
    /// asked for.
    private static func albumList(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeSortCriterion], Bool) -> BridgeListQueries<
            BridgeAlbumAppearance
        >
    {
        let list:
            @Sendable ([BridgeSortCriterion], Bool) -> BridgeListQueries<
                BridgeAlbumAppearance
            > = {
                sort,
                groupByArtist in
                var sections:
                    (
                        @Sendable () -> PulledValues<
                            [BridgeLibraryBrowseSection]
                        >
                    )?
                if groupByArtist {
                    sections = {
                        let read = handle.subscribeAlbumSections(
                            sortCriteria: sort
                        )
                        return PulledValues<[BridgeLibraryBrowseSection]>(
                            read
                        )
                    }
                }
                return BridgeListQueries<BridgeAlbumAppearance>(
                    handle: handle,
                    list: BridgeList.albumGrid(
                        sort: sort,
                        groupByArtist: groupByArtist
                    ),
                    sections: sections,
                    rows: Self.albumRows
                )
            }
        return list
    }

    /// The album grid's rows, including the other credits of grouped albums.
    private static func albumRows(
        _ rows: BridgeListRows
    ) -> [BridgeAlbumAppearance] {
        guard case .albums(let appearances) = rows else {
            preconditionFailure(
                "the album grid delivered rows of another list"
            )
        }
        return appearances
    }

    /// The composer list under each sort asked for, read through `handle`.
    private static func composerList(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeComposerSortCriterion]) -> BridgeListQueries<
            BridgeComposerSummary
        >
    {
        { sort in
            BridgeListQueries(
                handle: handle,
                list: .composers(sort: sort),
                rows: Self.composerRows
            )
        }
    }

    /// The artist list under each sort asked for, read through `handle`.
    private static func artistList(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeArtistSortCriterion]) -> BridgeListQueries<
            BridgeArtistSummary
        >
    {
        { sort in
            BridgeListQueries(
                handle: handle,
                list: .artists(sort: sort),
                rows: Self.artistRows
            )
        }
    }

    /// One composer's page rows, read through `handle`.
    private static func composerPageList(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable (String) -> BridgeListQueries<BridgeComposerDetailRow>
    {
        { artistId in
            BridgeListQueries(
                handle: handle,
                list: .composerPage(artistId: artistId),
                rows: Self.composerPageRows
            )
        }
    }

    /// Opens, through `handle`, the list of artists that match each text
    /// the person types into an artist picker.
    private static func artistSearch(
        _ handle: any AppHandleProtocol
    ) -> ArtistSearchOpener {
        { text in
            BridgeListQueries(
                handle: handle,
                list: .artistSearch(text: text),
                rows: Self.artistSearchRows
            )
        }
    }

    /// The Storage Manager list under each sort, filter and search text
    /// asked for, read through `handle`.
    private static func storageList(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable (
            BridgeStorageSort, BridgeStorageFilter, String
        ) -> BridgeListQueries<BridgeStorageRow>
    {
        { sort, filter, search in
            BridgeListQueries(
                handle: handle,
                list: .storage(sort: sort, filter: filter, search: search),
                rows: Self.storageRows
            )
        }
    }

    /// History's plays, everyone's or one person's, read through
    /// `handle`.
    private static func historyList(
        _ handle: any AppHandleProtocol
    ) -> @Sendable (String?) -> BridgeListQueries<BridgeHistoryPlay> {
        { person in
            BridgeListQueries(
                handle: handle,
                list: .history(person: person),
                rows: Self.historyRows
            )
        }
    }

    private static func historyRows(
        _ rows: BridgeListRows
    ) -> [BridgeHistoryPlay] {
        guard case .history(let rows) = rows else {
            preconditionFailure("History delivered rows of another list")
        }
        return rows
    }

    private static func storageRows(
        _ rows: BridgeListRows
    ) -> [BridgeStorageRow] {
        guard case .storage(let rows) = rows else {
            preconditionFailure(
                "the Storage Manager delivered rows of another list"
            )
        }
        return rows
    }

    private static func composerRows(
        _ rows: BridgeListRows
    ) -> [BridgeComposerSummary] {
        guard case .composers(let rows) = rows else {
            preconditionFailure(
                "the composer list delivered rows of another list"
            )
        }
        return rows
    }

    private static func artistRows(
        _ rows: BridgeListRows
    ) -> [BridgeArtistSummary] {
        guard case .artists(let rows) = rows else {
            preconditionFailure(
                "the artist list delivered rows of another list"
            )
        }
        return rows
    }

    private static func composerPageRows(
        _ rows: BridgeListRows
    ) -> [BridgeComposerDetailRow] {
        guard case .composerPage(let rows) = rows else {
            preconditionFailure(
                "a composer's page delivered rows of another list"
            )
        }
        return rows
    }

    private static func artistSearchRows(
        _ rows: BridgeListRows
    ) -> [BridgeArtistSearchResult] {
        guard case .artistSearch(let rows) = rows else {
            preconditionFailure(
                "the artist search delivered rows of another list"
            )
        }
        return rows
    }

    #if os(macOS)
        /// The Storage Manager inspector's read of a release, through
        /// `handle`.
        private static func storageInspector(
            _ handle: any AppHandleProtocol
        ) -> @Sendable () -> DetailQuery<BridgeStorageInspector> {
            { DetailQuery(handle.subscribeStorageInspector()) }
        }

        /// The Storage Manager inspector's read of one release file, through
        /// `handle`.
        private static func storageFile(
            _ handle: any AppHandleProtocol
        ) -> @Sendable () -> DetailQuery<BridgeFile> {
            { DetailQuery(handle.subscribeStorageFile()) }
        }

        /// The Storage sheet's read of a release's files, through `handle`.
        private static func releaseFiles(
            _ handle: any AppHandleProtocol
        ) -> @Sendable () -> ReleaseFilesQuery {
            { ReleaseFilesQuery(handle.subscribeReleaseFiles()) }
        }
    #else
        // A phone has no Storage Manager and no release file table: the
        // bindings hold none of their reads, and no screen opens one.
        private static func storageInspector(
            _: any AppHandleProtocol
        ) -> @Sendable () -> DetailQuery<BridgeStorageInspector> {
            { preconditionFailure("a phone has no Storage Manager inspector") }
        }

        private static func storageFile(
            _: any AppHandleProtocol
        ) -> @Sendable () -> DetailQuery<BridgeFile> {
            { preconditionFailure("a phone has no Storage Manager inspector") }
        }

        private static func releaseFiles(
            _: any AppHandleProtocol
        ) -> @Sendable () -> ReleaseFilesQuery {
            { preconditionFailure("a phone has no release file table") }
        }
    #endif
}

extension KeyedDetailQuery
where Id == BridgeAlbumDetailRequest, Value == BridgeAlbumDetail {
    init(_ subscription: AlbumDetailSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                KeyedDetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeRelease {
    init(_ subscription: ReleaseDetailSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeArtistDetail {
    init(_ subscription: ArtistDetailSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeComposerDetail {
    init(_ subscription: ComposerDetailSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgePlaylistDetail {
    init(_ subscription: PlaylistDetailSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeWorkDetail {
    init(_ subscription: WorkDetailSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

// The inspector's read exists in the desktop bindings only.
#if os(macOS)
    extension KeyedDetailQuery
    where Id == String, Value == BridgeStorageInspector {
        init(_ subscription: StorageInspectorSubscription) {
            self.init(
                setId: { try subscription.setId(id: $0) },
                values: PulledValues(subscription) {
                    DetailDelivery(id: $0.id, value: $0.value)
                }
            )
        }
    }

    extension KeyedDetailQuery where Id == String, Value == BridgeFile {
        init(_ subscription: StorageFileSubscription) {
            self.init(
                setId: { try subscription.setId(id: $0) },
                values: PulledValues(subscription) {
                    DetailDelivery(id: $0.id, value: $0.value)
                }
            )
        }
    }
#endif

/// A live read of the album grid's multi-selection: set the selected ids,
/// and take each value it delivers — the summary of every selected album
/// still in the library, beside the ids it was asked for.
public struct AlbumSelectionQuery: Sendable {
    public let setAlbums: @Sendable ([String]) throws -> Void
    public let values: PulledValues<BridgeAlbumSelectionSnapshot>

    public init(
        setAlbums: @escaping @Sendable ([String]) throws -> Void,
        values: PulledValues<BridgeAlbumSelectionSnapshot>
    ) {
        self.setAlbums = setAlbums
        self.values = values
    }

    init(_ subscription: AlbumSelectionSubscription) {
        self.init(
            setAlbums: { try subscription.setAlbums(albumIds: $0) },
            values: PulledValues(subscription)
        )
    }
}

/// A live library search whose query changes in place: set the text, or
/// `nil` for no search, and take each value it delivers, which names the query
/// it answers.
public struct LibrarySearch: Sendable {
    public let setQuery: @Sendable (String?) throws -> Void
    public let values: PulledValues<BridgeLibrarySearchSnapshot>

    public init(
        setQuery: @escaping @Sendable (String?) throws -> Void,
        values: PulledValues<BridgeLibrarySearchSnapshot>
    ) {
        self.setQuery = setQuery
        self.values = values
    }

    init(_ subscription: LibrarySearchSubscription) {
        self.init(
            setQuery: { _ = try subscription.setQuery(query: $0) },
            values: PulledValues(subscription)
        )
    }
}

/// Error raised by stub closures whose return type can't be defaulted
/// to a trivial value (e.g. compound bridge records). Shots don't
/// reach this in practice — the view tree just renders the placeholder
/// branch when the call throws.
public enum StubError: Error {
    case notImplemented
}
