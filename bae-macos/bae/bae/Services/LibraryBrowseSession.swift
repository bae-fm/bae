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

/// The composers browser's detail-pane target: nothing selected, a composer,
/// or a work reached directly (a
/// search result, a release's composer credit). Promoted out of `LibraryView`
/// alongside `LibraryBrowseSession` — navigation into this pane can be issued
/// while the library section is unmounted, so the selection must survive a
/// remount.
enum ComposerPaneSelection: Equatable {
    case none
    case composer(artistId: String)
    case work(workId: String)

    var composerId: String? {
        if case .composer(let artistId) = self {
            return artistId
        }
        return nil
    }

    var workId: String? {
        switch self {
        case .none:
            return nil
        case .composer:
            return nil
        case .work(let workId):
            return workId
        }
    }
}

// MARK: - PersonSeeAll

/// A section of a person's page opened to its whole list in the page's
/// place: the person and the section, with the words its title and its Back
/// button use.
struct PersonSeeAll {
    let artistId: String
    let personName: String
    let section: BridgePersonSectionKind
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
    var albumGrid = AlbumGridState()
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
    /// The section of the selected person's page open to its whole list, or
    /// `nil` while the page shows.
    private(set) var seeAll: PersonSeeAll?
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

    /// Select a composer. Used by a composer-list click and by cross-section
    /// navigation into a composer.
    func selectComposer(_ artistId: String) {
        seeAll = nil
        detailSelection = .composer(artistId: artistId)
    }

    /// Open a work directly, with no composer context (a work reached from a
    /// release credit or from another work's detail).
    func selectWork(_ workId: String) {
        seeAll = nil
        detailSelection = .work(workId: workId)
    }

    func selectArtist(_ artistId: String) {
        seeAll = nil
        selectedArtistId = artistId
    }

    // MARK: - Back

    /// Open a section of the selected person's page to its whole list.
    func openSeeAll(_ seeAll: PersonSeeAll) {
        self.seeAll = seeAll
    }

    /// The name of what Back goes back to from the page `mode` shows, or
    /// `nil` when `mode` shows no page: the person while a section's whole
    /// list shows, otherwise the list the page was opened from.
    func backTitle(in mode: LibraryBrowserMode) -> String? {
        switch mode {
        case .albums:
            return nil
        case .artists:
            if let seeAll { return seeAll.personName }
            return selectedArtistId == nil
                ? nil : String(localized: "Artists")
        case .composers:
            if let seeAll { return seeAll.personName }
            return detailSelection == .none
                ? nil : String(localized: "Composers")
        }
    }

    /// One step back from the page `mode` shows: from a section's whole list
    /// to the person's page, from the page to its list, which clears the
    /// selected artist or composer. The albums view shows no page, so it has
    /// no step back.
    func goBack(in mode: LibraryBrowserMode) {
        switch mode {
        case .albums:
            return
        case .artists, .composers:
            if seeAll != nil {
                seeAll = nil
                return
            }
        }
        switch mode {
        case .albums:
            break
        case .artists:
            selectedArtistId = nil
        case .composers:
            detailSelection = .none
        }
    }
}
