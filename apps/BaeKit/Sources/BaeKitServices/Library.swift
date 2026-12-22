import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation

/// Library reads — album/release lookups, pagination, search,
/// storage-summary listing, prefetching release detail, resolving
/// queue-input ids to flat track-id lists. The read side of the core's
/// catalog, narrow to what view layers ask for — plus the library page's
/// own display-preference writes (`setLibraryFullWidth`, `setAlbumHeadDetail`).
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
    /// The primary release of each album of `albumIds` the album list holds,
    /// in its order under one sort and grouping: what playing the grid's
    /// selection plays.
    public let releaseIdsInBrowseOrder:
        @Sendable (
            _ sortCriteria: [BridgeSortCriterion], _ albumIds: [String],
            _ groupByArtist: Bool
        ) async throws -> [String]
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
    /// A release's pictures grouped by source, which the gallery reads.
    public let releaseGallery:
        @Sendable () -> KeyedDetailQuery<
            BridgeReleaseGallery, GalleryRequest<String>
        >
    /// A work page's reads.
    public let workPageReads: WorkPageReads
    /// One live read of the album grid's multi-selection, pointed at each new
    /// selection in place.
    public let albumSelection: @Sendable () -> AlbumSelectionQuery
    /// Opens the live list of the artists that match an artist picker's
    /// text; each text gets its own list.
    public let artistSearch: ArtistSearchOpener
    /// History's plays, newest first: everyone's, or the plays of the person
    /// with the member id given.
    public let historyList:
        @Sendable (_ person: String?) -> BridgeListQueries<BridgeHistoryPlay>
    /// The tracks `choices` name, in their order: what an add to Up Next or
    /// to a playlist puts there. The albums go in the album list's order
    /// under one sort and grouping.
    public let trackIdsOfChoices:
        @Sendable (
            _ choices: [BridgeTrackChoice],
            _ sortCriteria: [BridgeSortCriterion], _ groupByArtist: Bool
        ) async throws -> [String]
    /// Whether the library page spans the window's full width instead of
    /// centering its content in a width-capped column. The write's config
    /// config subscription re-renders the page through `ConfigStore`.
    public let setLibraryFullWidth:
        @Sendable (_ enabled: Bool) async throws -> Void
    /// How much the album page's head shows of a release: the Detail setting.
    /// The write's config subscription re-renders the page through
    /// `ConfigStore`.
    public let setAlbumHeadDetail:
        @Sendable (_ detail: BridgeAlbumHeadDetail) async throws -> Void
    /// Orders Detail writes across the windows and panes of this open library.
    public let albumHeadDetailWrites = SerialCommands()
    /// The writes that make a playlist and change one.
    public let playlistWrites: PlaylistWrites
    /// The reads of the playlist screens.
    public let playlistReads: PlaylistReads
    /// The reads of the album page.
    public let albumPageReads: AlbumPageReads
    /// The reads of the Storage Manager.
    public let storageManagerReads: StorageManagerReads
    /// The reads of a person's page.
    public let personReads: PersonReads
    /// The reads of the tracks a person picks in a list.
    public let trackListReads: TrackListReads
    /// The writes that rate, heart, delete and choose the primary release of
    /// an album.
    public let albumWrites: AlbumWrites
    /// Where a write that the library starts for a view, such as a rating,
    /// counts until it ends.
    public let unanswered: UnansweredCount?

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
        releaseIdsInBrowseOrder:
            @escaping @Sendable ([BridgeSortCriterion], [String], Bool)
            async throws -> [String] = { _, _, _ in
                throw StubError.notImplemented
            },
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
        releaseGallery:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeReleaseGallery, GalleryRequest<String>
            > = {
                fatalError("Library release gallery is not installed")
            },
        workPageReads: WorkPageReads = WorkPageReads(),
        albumSelection: @escaping @Sendable () -> AlbumSelectionQuery = {
            fatalError("Library album selection is not installed")
        },
        artistSearch: @escaping ArtistSearchOpener = { _ in
            fatalError("Library artist search is not installed")
        },
        historyList:
            @escaping @Sendable (String?) -> BridgeListQueries<
                BridgeHistoryPlay
            > = { _ in fatalError("Library history list is not installed") },
        trackIdsOfChoices:
            @escaping @Sendable (
                [BridgeTrackChoice], [BridgeSortCriterion], Bool
            ) async throws -> [String] = { _, _, _ in
                throw StubError.notImplemented
            },
        setLibraryFullWidth: @escaping @Sendable (Bool) async throws -> Void = {
            _ in throw StubError.notImplemented
        },
        setAlbumHeadDetail:
            @escaping @Sendable (BridgeAlbumHeadDetail) async throws -> Void = {
                _ in throw StubError.notImplemented
            },
        playlistWrites: PlaylistWrites = PlaylistWrites(),
        playlistReads: PlaylistReads = PlaylistReads(),
        albumPageReads: AlbumPageReads = AlbumPageReads(),
        storageManagerReads: StorageManagerReads = StorageManagerReads(),
        personReads: PersonReads = PersonReads(),
        trackListReads: TrackListReads = TrackListReads(),
        albumWrites: AlbumWrites = AlbumWrites(),
        unanswered: UnansweredCount? = nil
    ) {
        self.albumList = albumList
        self.albumPlaceReads = albumPlaceReads
        self.albumIdsBetween = albumIdsBetween
        self.releaseIdsInBrowseOrder = releaseIdsInBrowseOrder
        self.composerList = composerList
        self.artistList = artistList
        self.librarySearch = librarySearch
        self.releaseGallery = releaseGallery
        self.workPageReads = workPageReads
        self.albumSelection = albumSelection
        self.artistSearch = artistSearch
        self.historyList = historyList
        self.trackIdsOfChoices = trackIdsOfChoices
        self.setLibraryFullWidth = setLibraryFullWidth
        self.setAlbumHeadDetail = setAlbumHeadDetail
        self.playlistWrites = playlistWrites
        self.playlistReads = playlistReads
        self.albumPageReads = albumPageReads
        self.storageManagerReads = storageManagerReads
        self.personReads = personReads
        self.trackListReads = trackListReads
        self.albumWrites = albumWrites
        self.unanswered = unanswered
    }

    #if DEBUG
        // periphery:ignore
        public static func stub() -> Library { Library() }
    #endif
}

extension Library {
    // The desktop import surfaces reach the import service through `Importer`,
    // not here; this `handle`-wiring convenience initializer covers the reads
    // every app's library makes. The desktop's reads of a release's files are
    // `StorageReads`.
    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) {
        self.init(
            albumList: Self.albumList(handle, unanswered: unanswered),
            albumPlaceReads: Self.albumPlaceReads(
                handle,
                unanswered: unanswered
            ),
            albumIdsBetween: Self.albumIdsBetween(handle),
            releaseIdsInBrowseOrder: Self.releaseIdsInBrowseOrder(handle),
            composerList: Self.composerList(handle, unanswered: unanswered),
            artistList: Self.artistList(handle, unanswered: unanswered),
            librarySearch: {
                LibrarySearch(
                    handle.search().subscribeLibrarySearch(),
                    unanswered: unanswered
                )
            },
            releaseGallery: {
                KeyedDetailQuery(
                    handle.albums().subscribeReleaseGallery(),
                    unanswered: unanswered
                )
            },
            workPageReads: WorkPageReads(
                handle: handle,
                unanswered: unanswered
            ),
            albumSelection: {
                AlbumSelectionQuery(
                    handle.albums().subscribeAlbumSelection(),
                    unanswered: unanswered
                )
            },
            artistSearch: Self.artistSearch(handle, unanswered: unanswered),
            historyList: Self.historyList(handle, unanswered: unanswered),
            trackIdsOfChoices: Self.trackIdsOfChoices(handle),
            setLibraryFullWidth: {
                try await handle.settings().setLibraryFullWidth(enabled: $0)
            },
            setAlbumHeadDetail: {
                try await handle.settings().setAlbumHeadDetail(detail: $0)
            },
            playlistWrites: .live(handle),
            playlistReads: PlaylistReads(
                handle: handle,
                unanswered: unanswered
            ),
            albumPageReads: AlbumPageReads(
                handle: handle,
                unanswered: unanswered
            ),
            storageManagerReads: StorageManagerReads(
                handle: handle,
                unanswered: unanswered
            ),
            personReads: PersonReads(handle: handle, unanswered: unanswered),
            trackListReads: TrackListReads(handle: handle),
            albumWrites: .live(handle),
            unanswered: unanswered
        )
    }

    /// The track ids of what an add names, read through `handle`.
    private static func trackIdsOfChoices(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeTrackChoice], [BridgeSortCriterion], Bool)
        async throws -> [String]
    {
        {
            try await handle.trackIdsOfChoices(
                choices: $0,
                sortCriteria: $1,
                groupByArtist: $2
            )
        }
    }

    /// Where an album's card is in the album list, read live through
    /// `handle`.
    private static func albumPlaceReads(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    )
        -> @Sendable ([BridgeSortCriterion], String, Bool, String?)
        -> PulledValues<BridgeAlbumPlace?>
    {
        {
            PulledValues(
                handle.albums()
                    .subscribeAlbumPlace(
                        sortCriteria: $0,
                        albumId: $1,
                        groupByArtist: $2,
                        sectionId: $3
                    ),
                unanswered: unanswered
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
            try await handle.albums()
                .albumIdsBetween(
                    sortCriteria: $0,
                    groupByArtist: $1,
                    fromAlbumId: $2,
                    fromSectionId: $3,
                    toAlbumId: $4,
                    toSectionId: $5
                )
        }
    }

    /// The primary releases of the album list's albums of a selection, in its
    /// order, read through `handle`.
    private static func releaseIdsInBrowseOrder(
        _ handle: any AppHandleProtocol
    )
        -> @Sendable ([BridgeSortCriterion], [String], Bool) async throws
        -> [String]
    {
        {
            try await handle.albums()
                .releaseIdsInBrowseOrder(
                    sortCriteria: $0,
                    albumIds: $1,
                    groupByArtist: $2
                )
        }
    }

    /// The album list read through `handle`, under each sort and grouping
    /// asked for.
    private static func albumList(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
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
                        let read = handle.albums()
                            .subscribeAlbumSections(
                                sortCriteria: sort
                            )
                        return PulledValues<[BridgeLibraryBrowseSection]>(
                            read,
                            unanswered: unanswered
                        )
                    }
                }
                return BridgeListQueries<BridgeAlbumAppearance>(
                    albums: handle.albums(),
                    unanswered: unanswered,
                    list: .albumGrid(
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
        _ rows: BridgeAlbumsListRows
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
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    )
        -> @Sendable ([BridgeComposerSortCriterion]) -> BridgeListQueries<
            BridgeComposerSummary
        >
    {
        { sort in
            BridgeListQueries(
                albums: handle.albums(),
                unanswered: unanswered,
                list: .composers(sort: sort),
                rows: Self.composerRows
            )
        }
    }

    /// The artist list under each sort asked for, read through `handle`.
    private static func artistList(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    )
        -> @Sendable ([BridgeArtistSortCriterion]) -> BridgeListQueries<
            BridgeArtistSummary
        >
    {
        { sort in
            BridgeListQueries(
                albums: handle.albums(),
                unanswered: unanswered,
                list: .artists(sort: sort),
                rows: Self.artistRows
            )
        }
    }

    /// Opens, through `handle`, the list of artists that match each text
    /// the person types into an artist picker.
    private static func artistSearch(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) -> ArtistSearchOpener {
        { text in
            BridgeListQueries(
                people: handle.people(),
                unanswered: unanswered,
                list: .artistSearch(text: text),
                rows: Self.artistSearchRows
            )
        }
    }

    /// History's plays, everyone's or one person's, read through
    /// `handle`.
    private static func historyList(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) -> @Sendable (String?) -> BridgeListQueries<BridgeHistoryPlay> {
        { person in
            BridgeListQueries(
                handle: handle,
                unanswered: unanswered,
                list: .history(member: person),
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

    private static func composerRows(
        _ rows: BridgeAlbumsListRows
    ) -> [BridgeComposerSummary] {
        guard case .composers(let rows) = rows else {
            preconditionFailure(
                "the composer list delivered rows of another list"
            )
        }
        return rows
    }

    private static func artistRows(
        _ rows: BridgeAlbumsListRows
    ) -> [BridgeArtistSummary] {
        guard case .artists(let rows) = rows else {
            preconditionFailure(
                "the artist list delivered rows of another list"
            )
        }
        return rows
    }

    private static func artistSearchRows(
        _ rows: BridgePeopleListRows
    ) -> [BridgeArtistSearchResult] {
        guard case .artistSearch(let rows) = rows else {
            preconditionFailure(
                "the artist search delivered rows of another list"
            )
        }
        return rows
    }
}

extension KeyedDetailQuery
where Id == String, Value == BridgeReleaseStorageBand {
    init(
        _ subscription: ReleaseStorageBandSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

// The inspector's reads exist in the desktop bindings only.
#if os(macOS)

    extension KeyedDetailQuery
    where Id == String, Value == BridgeStorageInspector {
        init(
            _ subscription: StorageInspectorSubscription,
            unanswered: UnansweredCount?
        ) {
            self.init(
                setId: { try subscription.setId(id: $0) },
                values: PulledValues(subscription, unanswered: unanswered) {
                    DetailDelivery(id: $0.id, value: $0.value)
                }
            )
        }
    }

    extension KeyedDetailQuery where Id == String, Value == BridgeFile {
        init(
            _ subscription: StorageFileSubscription,
            unanswered: UnansweredCount?
        ) {
            self.init(
                setId: { try subscription.setId(id: $0) },
                values: PulledValues(subscription, unanswered: unanswered) {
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

    init(
        _ subscription: AlbumSelectionSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setAlbums: { try subscription.setAlbums(albumIds: $0) },
            values: PulledValues(subscription, unanswered: unanswered)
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

    init(
        _ subscription: LibrarySearchSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setQuery: { _ = try subscription.setQuery(query: $0) },
            values: PulledValues(subscription, unanswered: unanswered)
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
