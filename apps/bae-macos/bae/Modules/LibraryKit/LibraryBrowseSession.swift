import AlbumGrid
import BaeKit
import BaeKitServices
import BaeKitStore
import Combine
import Foundation
import MacServices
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

// MARK: - PersonSeeAll

/// A section of a person's page opened to its whole list in the page's
/// place: the person and the section, with the words its title and its Back
/// button use.
public struct PersonSeeAll {
    public let personId: String
    public let personName: String
    public let section: BridgePersonSectionKind

    public init(
        personId: String,
        personName: String,
        section: BridgePersonSectionKind
    ) {
        self.personId = personId
        self.personName = personName
        self.section = section
    }
}

// MARK: - LibraryBackTarget

/// What the Library's Back goes back to.
public enum LibraryBackTarget: Hashable {
    /// A section of a person's page shown as its whole list, which goes back
    /// to the page.
    case seeAll(personName: String)
    case album(String)
    /// A person's or a work's page.
    case page(LibraryPage)
    /// The view the Library shows, by its name.
    case view(LibraryBrowserMode)
}

/// The one step of Back, taken from what the Library showed when the button
/// drew: the step names its page, so a Back that drew before the Library
/// changed closes that page or none.
public enum LibraryBackStep: Equatable {
    /// Close the whole list a section of the person's page shows.
    case endSeeAll
    /// Close the page that fills the Library.
    case close(LibraryPage)
    /// Clear the person picked beside the artists list.
    case clearArtistPick
    /// Clear the composer picked beside the composers list.
    case clearComposerPick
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
public final class LibraryBrowseSession {
    public let albumGrouping: AlbumGrouping
    public let albums: BrowseListSlot<AlbumList, BridgeSortCriterion>
    public let composers:
        BrowseListSlot<ComposerList, BridgeComposerSortCriterion>
    public let artists: BrowseListSlot<ArtistList, BridgeArtistSortCriterion>

    /// Album-grid multi-selection, a browsing-session concern owned here (the
    /// Storage Manager precedent) and passed down to the grid.
    public let albumSelection: AlbumGridSelection
    /// What the album grid keeps while the library is out of view.
    public var albumGrid = AlbumGridState()
    /// What the artists list keeps of its scroll while it is out of view.
    public let artistsScroll = KeptScroll()
    /// What the composers list keeps of its scroll while it is out of view.
    public let composersScroll = KeptScroll()
    /// The composers browser's detail-pane target. Views read it and call the
    /// `select…` methods below to change it — they never assign it directly.
    /// The composer the composers list picked, which the detail pane shows.
    /// The session keeps it, so the selection survives a remount of the
    /// library.
    public private(set) var selectedComposerId: String?
    /// The selected artist in the artists browser, or `nil` before any
    /// selection. Views read it and call `selectArtist(_:)`.
    public private(set) var selectedArtistId: String?
    /// The section of the selected person's page open to its whole list, or
    /// `nil` while the page shows.
    public private(set) var seeAll: PersonSeeAll?
    @ObservationIgnored
    private let uiStore: UiStore

    public init(
        library: Library,
        uiStore: UiStore
    ) {
        self.uiStore = uiStore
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
            defaultCriterion: BridgeComposerSortCriterion(
                field: .name,
                direction: .ascending
            ),
            onInvalidSavedSort: { Self.reportInvalidSort(in: uiStore) },
            makeList: {
                ComposerList(
                    queries: library.composerList($0),
                    onError: { uiStore.showError($0) }
                )
            }
        )
        artists = BrowseListSlot(
            defaultsKey: "libraryArtistSortCriteria",
            defaultCriterion: BridgeArtistSortCriterion(
                field: .name,
                direction: .ascending
            ),
            onInvalidSavedSort: { Self.reportInvalidSort(in: uiStore) },
            makeList: {
                ArtistList(
                    queries: library.artistList($0),
                    onError: { uiStore.showError($0) }
                )
            }
        )
    }

    private static func makeAlbumList(
        library: Library,
        uiStore: UiStore,
        grouping: AlbumGrouping
    ) -> BrowseListSlot<AlbumList, BridgeSortCriterion> {
        BrowseListSlot(
            defaultsKey: "librarySortCriteria",
            defaultCriterion: BridgeSortCriterion(
                field: .dateAdded,
                direction: .descending
            ),
            onInvalidSavedSort: { Self.reportInvalidSort(in: uiStore) },
            makeList: {
                AlbumList(
                    queries: library.albumList($0, grouping.byArtist),
                    onError: { uiStore.showError($0) }
                )
            }
        )
    }

    private static func reportInvalidSort(in uiStore: UiStore) {
        uiStore.showError(
            String(
                localized:
                    "The saved sort is invalid. The library uses the default sort."
            )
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
    public var canShuffle: Bool? {
        albums.list?.canShuffle
    }

    public func start() {
        albums.startLoad()
    }

    public func setGroupAlbumsByArtist(_ enabled: Bool) {
        albumGrouping.setByArtist(enabled)
        albums.startLoad()
    }

    // MARK: - Detail-pane selection

    /// Select the composer a click in the composers list picked.
    public func selectComposer(_ personId: String) {
        seeAll = nil
        selectedComposerId = personId
    }

    public func selectArtist(_ personId: String) {
        seeAll = nil
        selectedArtistId = personId
    }

    // MARK: - Back

    /// Open a section of the selected person's page to its whole list.
    public func openSeeAll(_ seeAll: PersonSeeAll) {
        self.seeAll = seeAll
    }

    /// The person picked beside the list `mode` shows.
    private func pickedPersonId(in mode: LibraryBrowserMode) -> String? {
        switch mode {
        case .albums: nil
        case .artists: selectedArtistId
        case .composers: selectedComposerId
        }
    }

    /// The person whose page the Library shows: the page that fills it, or
    /// else the one picked beside the list `mode` shows.
    private func shownPersonId(in mode: LibraryBrowserMode) -> String? {
        if let page = uiStore.libraryPages.last {
            if case .person(let personId) = page { return personId }
            return nil
        }
        return pickedPersonId(in: mode)
    }

    /// The section of the shown person's page open to its whole list.
    private func shownSeeAll(in mode: LibraryBrowserMode) -> PersonSeeAll? {
        guard let seeAll, seeAll.personId == shownPersonId(in: mode) else {
            return nil
        }
        return seeAll
    }

    /// What Back goes back to from what the Library shows in `mode`, or `nil`
    /// when there is nothing to go back to: the person while a section's whole
    /// list shows, else what the Library showed before the page that fills it
    /// opened, else the list a picked person was picked from.
    public func backTarget(in mode: LibraryBrowserMode) -> LibraryBackTarget? {
        if let seeAll = shownSeeAll(in: mode) {
            return .seeAll(personName: seeAll.personName)
        }
        let pages = uiStore.libraryPages
        if pages.count >= 2 {
            return .page(pages[pages.count - 2])
        }
        if pages.count == 1, mode == .albums,
            let albumId = uiStore.selectedAlbumId
        {
            return .album(albumId)
        }
        let pickedPerson = pickedPersonId(in: mode)
        if let pickedPerson, pages.count == 1 {
            return .page(.person(pickedPerson))
        }
        if pages.count == 1 || pickedPerson != nil { return .view(mode) }
        return nil
    }

    /// The step Back takes from what the Library shows in `mode`: from a
    /// section's whole list to the person's page, from the page that fills
    /// the Library to what it showed before, from a person picked beside a
    /// list to the list. `nil` when there is none: the albums view with no
    /// page open.
    public func backStep(in mode: LibraryBrowserMode) -> LibraryBackStep? {
        if shownSeeAll(in: mode) != nil { return .endSeeAll }
        if let page = uiStore.libraryPages.last { return .close(page) }
        switch mode {
        case .albums: return nil
        case .artists: return selectedArtistId == nil ? nil : .clearArtistPick
        case .composers:
            return selectedComposerId == nil ? nil : .clearComposerPick
        }
    }

    /// Take `step`.
    public func goBack(_ step: LibraryBackStep) {
        switch step {
        case .endSeeAll:
            seeAll = nil
        case .close(let page):
            uiStore.closeLibraryPage(page)
        case .clearArtistPick:
            selectedArtistId = nil
        case .clearComposerPick:
            selectedComposerId = nil
        }
    }
}
