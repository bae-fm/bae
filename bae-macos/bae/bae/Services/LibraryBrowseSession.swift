import BaeKit
import Combine
import Foundation
import Observation

/// The album grid's multi-selection read live through one query, opened on
/// the first selection: an album the read finds gone leaves the selection,
/// wherever in the grid it sits, loaded or not. A new selection moves the
/// same query.
@MainActor
private final class SelectedAlbums {
    private let library: Library
    private let uiStore: UiStore
    private weak var selection: AlbumGridSelection?
    private var query: AlbumSelectionQuery?
    private var deliveries:
        ScreenSubscription<PulledValues<BridgeAlbumSelectionSnapshot>>?

    init(library: Library, uiStore: UiStore) {
        self.library = library
        self.uiStore = uiStore
    }

    func makeSelection() -> AlbumGridSelection {
        precondition(self.selection == nil)
        let selection = AlbumGridSelection { [self] selectedIds in
            selectionChanged(selectedIds)
        }
        self.selection = selection
        return selection
    }

    func selectionChanged(_ selectedIds: Set<String>) {
        if selectedIds.isEmpty && query == nil { return }
        do {
            try (query ?? open()).setAlbums(selectedIds.sorted())
        }
        catch {
            uiStore.showError(error)
        }
    }

    private func open() -> AlbumSelectionQuery {
        let query = library.albumSelection()
        self.query = query
        deliveries = ScreenSubscription(
            query.values,
            onValue: { [weak self] snapshot in self?.deliver(snapshot) },
            onError: { [weak self] error in self?.readFailed(error) }
        )
        return query
    }

    private func deliver(_ snapshot: BridgeAlbumSelectionSnapshot) {
        guard !snapshot.gone.isEmpty else { return }
        selection?.remove(snapshot.gone)
    }

    /// A failed read ends it; the next selection opens another.
    private func readFailed(_ error: any Error) {
        uiStore.showError(error)
        deliveries?.stop()
        deliveries = nil
        query = nil
    }
}

// MARK: - ComposerPaneSelection

/// The composers browser's detail-pane target: nothing selected, a composer
/// (optionally drilled into one of its works), or a work reached directly (a
/// search result, a release's composer credit). Promoted out of `LibraryView`
/// alongside `LibraryBrowseSession` — navigation into this pane can be issued
/// while the library section is unmounted, so the selection must survive a
/// remount.
enum ComposerPaneSelection: Equatable {
    case none
    case composer(artistId: String, workId: String?)
    case work(workId: String)

    var composerId: String? {
        if case .composer(let artistId, _) = self {
            return artistId
        }
        return nil
    }

    var workId: String? {
        switch self {
        case .none:
            return nil
        case .composer(_, let workId):
            return workId
        case .work(let workId):
            return workId
        }
    }
}

// MARK: - LibraryBrowseSession

/// The library browser's session state: the album/composer/artist list slots,
/// each holding its live list and sort
/// criteria (see `BrowseListSlot`), plus the current selections. Constructed
/// once at the app root, alongside `UiStore` — so unmounting `LibraryView` on
/// a tab switch loses none of it. The lists stay warm (no reload flash on
/// remount) and the selections persist; `LibraryView` reads this session and
/// calls its methods rather than owning the state itself.
///
/// Detail payload subscriptions derived from these selections live in the
/// app-owned `LibraryProjectionStore`; the view reports selection changes and
/// renders its delivered values.
@MainActor
@Observable
final class LibraryBrowseSession {
    let albumGrouping: AlbumGrouping
    let albums: BrowseListSlot<AlbumList, BridgeSortCriterion>
    let composers: BrowseListSlot<ComposerList, BridgeComposerSortCriterion>
    let artists: BrowseListSlot<ArtistList, BridgeArtistSortCriterion>

    /// Album-grid multi-selection, a browsing-session concern owned here (the
    /// Storage Manager precedent) and passed down to the grid.
    let albumSelection: AlbumGridSelection
    /// What the album grid keeps while the library is out of view.
    private(set) var albumGrid = AlbumGridState()
    /// How far the library's header has collapsed, which the library keeps
    /// while it is out of view, so that its first frame draws the header as
    /// it left.
    let headerCollapse = HeaderCollapse()
    /// The composers browser's detail-pane target. Views read it and call the
    /// `select…` methods below to change it — they never assign it directly.
    private(set) var detailSelection: ComposerPaneSelection = .none
    /// The selected artist in the artists browser, or `nil` before any
    /// selection. Views read it and call `selectArtist(_:)`.
    private(set) var selectedArtistId: String?
    /// Takes the navigations `UiStore.libraryNavigations` sends, for as long
    /// as the session lives.
    @ObservationIgnored
    private var navigations: AnyCancellable?

    init(
        library: Library,
        uiStore: UiStore
    ) {
        let selectedAlbums = SelectedAlbums(
            library: library,
            uiStore: uiStore
        )
        self.albumSelection = selectedAlbums.makeSelection()
        let albumGrouping = AlbumGrouping()
        self.albumGrouping = albumGrouping
        albums = Self.makeAlbumList(
            library: library,
            uiStore: uiStore,
            grouping: albumGrouping
        )
        composers = BrowseListSlot(
            defaultsKey: "libraryComposerSortCriteria",
            defaultCriteria: [
                BridgeComposerSortCriterion(
                    field: .name,
                    direction: .ascending
                )
            ],
            makeList: {
                ComposerList(
                    queries: library.composerList($0),
                    onError: { uiStore.showError($0) }
                )
            }
        )
        artists = BrowseListSlot(
            defaultsKey: "libraryArtistSortCriteria",
            defaultCriteria: [
                BridgeArtistSortCriterion(field: .name, direction: .ascending)
            ],
            makeList: {
                ArtistList(
                    queries: library.artistList($0),
                    onError: { uiStore.showError($0) }
                )
            }
        )
        navigations = uiStore.libraryNavigations.requests.sink {
            [weak self] target in
            MainActor.assumeIsolated { self?.open(target) }
        }
    }

    private static func makeAlbumList(
        library: Library,
        uiStore: UiStore,
        grouping: AlbumGrouping
    ) -> BrowseListSlot<AlbumList, BridgeSortCriterion> {
        BrowseListSlot(
            defaultsKey: "librarySortCriteria",
            defaultCriteria: [
                BridgeSortCriterion(field: .dateAdded, direction: .descending)
            ],
            makeList: {
                AlbumList(
                    queries: library.albumList($0, grouping.byArtist),
                    onError: { uiStore.showError($0) }
                )
            }
        )
    }

    /// How many albums the open library holds, as the album list's query
    /// counted them, or `nil` before it has. An empty composer or artist list
    /// reads this count to say why it is empty.
    var albumTotal: Int? {
        albums.list?.itemCount
    }

    /// Whether the library holds a track to shuffle, as the album list's
    /// count says it, or `nil` before it has counted. The Playback menu
    /// enables Shuffle Library while this is true.
    var canShuffle: Bool? {
        albums.list?.canShuffle
    }

    func start() {
        albums.startLoad()
    }

    #if DEBUG
        /// Forgets what the album grid kept, as a session that has not shown
        /// the library does: a grid test starts each window from there.
        func resetAlbumGridForTesting() {
            albumGrid = AlbumGridState()
            headerCollapse.reportScroll(offset: 0)
        }
    #endif

    func setGroupAlbumsByArtist(_ enabled: Bool) {
        albumGrouping.setByArtist(enabled)
        albums.startLoad()
    }

    // MARK: - Detail-pane selection

    /// Select what a navigation asks to open. The navigation itself switches
    /// the browser to the mode that shows it.
    private func open(_ target: LibraryNavigationTarget) {
        switch target {
        case .artist(let artistId):
            selectArtist(artistId)
        case .composer(let artistId):
            selectComposer(artistId)
        case .work(let workId):
            selectWork(workId)
        }
    }

    /// Select a composer with no work drilled into yet (the composer's
    /// overview). Used by a composer-list click and by cross-section
    /// navigation into a composer.
    func selectComposer(_ artistId: String) {
        detailSelection = .composer(artistId: artistId, workId: nil)
    }

    /// Drill into a specific work within a composer, keeping the composer as
    /// the pane's context.
    func selectComposerWork(artistId: String, workId: String) {
        detailSelection = .composer(artistId: artistId, workId: workId)
    }

    /// Open a work directly, with no composer context (a work reached from a
    /// release credit or from another work's detail).
    func selectWork(_ workId: String) {
        detailSelection = .work(workId: workId)
    }

    func selectArtist(_ artistId: String) {
        selectedArtistId = artistId
    }
}
