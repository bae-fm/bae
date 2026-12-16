import AlbumGrid
import AlbumPage
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import LibraryBrowse
import LibraryKit
import MacServices
import PageHeading
import SwiftUI

public struct LibraryView: View {
    @CountsBody(LibraryView.self)
    private var countsBody

    @Environment(Playback.self)
    var playback
    @Environment(Queue.self)
    var queue
    @Environment(Library.self)
    var library
    @Environment(UiStore.self)
    var uiStore
    @Environment(LibraryBrowseSession.self)
    var session
    @Environment(ConfigStore.self)
    var configStore
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections
    /// The scroll views of the page under the header, which the header over
    /// the pages other than the album grid follows. The album grid collapses
    /// the heading it places itself.
    @State
    private var pageScrolls = LibraryPageScrolls()
    /// The album a grid card's menu asked to delete, while its confirmation
    /// shows.
    @State
    private var albumIdPendingDelete: String?
    /// The read Retry started on the failed albums view.
    @State
    private var retryRead = CancellableTaskSlot()

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            if !showsAlbumGrid {
                libraryHeader
            }
            Group {
                if let page = uiStore.libraryPages.last {
                    pageContent(page)
                }
                else {
                    switch uiStore.libraryBrowserMode {
                    case .albums:
                        albumContent
                    case .composers:
                        composerContent
                    case .artists:
                        artistContent
                    }
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .environment(\.libraryPageScrolls, pageScrolls)
        }
        .background { PageBackground() }
        .readTask(id: uiStore.libraryBrowserMode) {
            switch uiStore.libraryBrowserMode {
            case .albums:
                break
            case .composers:
                await session.composers.ensureLoaded()
            case .artists:
                await session.artists.ensureLoaded()
            }
        }
        .readTask { libraryProjections.activatePlaylists() }
        .onDisappear { retryRead.cancel() }
        // A work page with nothing to show says why in its own place; a
        // failure over the page it shows takes the alert.
        .onChange(of: libraryProjections.work.error?.line) { _, line in
            if let line, libraryProjections.work.value != nil {
                uiStore.showError(line)
            }
        }
        .countsLayout(countsBody)
    }
}

extension LibraryView {
    /// Play the grid's albums `albumIds`, in the grid's order, which core
    /// reads.
    private func playAlbums(_ albumIds: [String]) {
        let order = AlbumGridOrder(session: session)
        let library = library
        let playback = playback
        let uiStore = uiStore
        Task {
            do {
                playback.playReleases(
                    try await order.releaseIds(albumIds, in: library)
                )
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    /// Delete the album `albumId`; a failure leaves the album in the grid
    /// and says why.
    private func deleteAlbum(_ albumId: String) {
        let library = library
        let uiStore = uiStore
        Task {
            do {
                try await library.albumWrites.deleteAlbum(albumId)
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    private var queueActions: QueueActions {
        QueueActions(library: library, queue: queue, uiStore: uiStore)
    }

    /// Whether the page spans the window instead of the capped column.
    private var fullWidth: Bool {
        configStore.config.libraryFullWidth
    }

    /// Whether the Library shows the album grid, which places the heading
    /// above its cards itself.
    private var showsAlbumGrid: Bool {
        guard uiStore.libraryPages.isEmpty,
            uiStore.libraryBrowserMode == .albums,
            case .grid = albumsShown
        else { return false }
        return true
    }

    /// The header above every page but the album grid, in the library's
    /// capped column.
    private var libraryHeader: some View {
        HeadingInsetLayout(inset: { width in
            AlbumGridMetrics(width: width, fullWidth: fullWidth).leadingInset
        }) {
            LibraryPageHeading(content: headingContent(), scrolls: pageScrolls)
        }
        .frame(maxWidth: .infinity)
    }

    /// What the library's heading shows; its view name switches modes. Over a
    /// page opened in place it is Back alone.
    private func headingContent(inGrid: Bool = false) -> LibraryHeadingContent {
        let hasBack =
            !inGrid
            && session.backStep(in: uiStore.libraryBrowserMode) != nil
        return LibraryHeadingContent(
            back: hasBack ? AnyView(MacLibraryBack()) : nil,
            controls: uiStore.libraryPages.isEmpty
                ? AnyView(headingControls) : nil
        )
    }

    @ViewBuilder
    private var headingControls: some View {
        switch uiStore.libraryBrowserMode {
        case .albums:
            MacCheckbox(
                "Group by artist",
                isOn: Binding(
                    get: { session.albumGrouping.byArtist },
                    set: { session.setGroupAlbumsByArtist($0) }
                )
            )
            MacSortCriteriaContainer(slot: session.albums)
        case .composers:
            MacSortCriteriaContainer(slot: session.composers)
        case .artists:
            MacSortCriteriaContainer(slot: session.artists)
        }
    }

    /// What the albums view shows of the album list.
    private enum AlbumsShown {
        /// The first page is a local read; nothing shows until it lands.
        case reading
        case failed(AlbumList, DisplayError)
        case empty
        case grid(AlbumGridSource)
    }

    private var albumsShown: AlbumsShown {
        guard let albums = session.albums.shown else { return .reading }
        if let error = albums.list.initialLoadError {
            return .failed(albums.list, error)
        }
        if albums.list.count?.rows == 0 { return .empty }
        return .grid(albums)
    }

    private var albumContent: some View {
        Group {
            switch albumsShown {
            case .reading:
                Color.clear
            case .failed(let albumList, let error):
                MacNotice(
                    title: String(localized: "Could not read your library"),
                    advice: nil,
                    error: error,
                    look: .centered,
                    action: error.retryAction {
                        retryRead.replace { await albumList.loadInitial() }
                    }
                )
            case .empty:
                LibraryEmptyState(title: "No albums")
                    // The last album left the list with no grid to see it
                    // go, so no album stays open.
                    .onAppear {
                        uiStore.closeAlbumDetail()
                        session.albumGrid.closeDetail()
                    }
            case .grid(let albums):
                MacAlbumGrid(
                    source: albums,
                    fullWidth: fullWidth,
                    selection: session.albumSelection,
                    onPlay: { albumIds in playAlbums(albumIds) },
                    onAddToQueue: { albumIds in
                        queueActions.addAlbumsToQueue(
                            albumIds,
                            order: AlbumGridOrder(session: session)
                        )
                    },
                    onAddNext: { albumIds in
                        queueActions.addAlbumsNext(
                            albumIds,
                            order: AlbumGridOrder(session: session)
                        )
                    },
                    onDeleteAlbum: { albumId in
                        albumIdPendingDelete = albumId
                    },
                    state: session.albumGrid,
                    heading: headingContent(inGrid: true),
                    expansionContent: { albumId, reader in
                        AlbumDetailView(
                            albumId: albumId,
                            library: library,
                            pageReader: reader
                        )
                        .equatable()
                    }
                )
                .deleteAlbumConfirmation(
                    albumId: $albumIdPendingDelete,
                    onDelete: deleteAlbum
                )
            }
        }
    }

    /// The page that fills the Library, in place of what it showed.
    private func pageContent(_ page: LibraryPage) -> some View {
        MacLibraryPage(besideList: false) {
            switch page {
            case .person(let personId):
                MacPersonPage(personId: personId)
            case .work(let workId):
                MacWorkPage(workId: workId)
            }
        }
        .libraryContentContainer(fullWidth: fullWidth)
    }

    private var composerContent: some View {
        Group {
            if let composerList = session.composers.list {
                if let error = composerList.initialLoadError {
                    MacNotice(
                        title: String(localized: "Could not read your library"),
                        advice: nil,
                        error: error,
                        look: .centered,
                        action: error.retryAction {
                            Task { await composerList.loadInitial() }
                        }
                    )
                }
                else if composerList.count?.rows == 0 {
                    LibraryEmptyState(
                        title: "No composers",
                        nothingCredited: "No composer credits in your library"
                    )
                }
                else {
                    MacBrowseSplit {
                        BrowseList(
                            list: composerList,
                            kept: session.composersScroll
                        ) { index in
                            composerRow(at: index, list: composerList)
                        }
                    } detail: {
                        ComposerDetailPane()
                    }
                    .libraryContentContainer(fullWidth: fullWidth)
                }
            }
            else {
                // The first page is a local read; nothing shows until it lands.
                Color.clear
            }
        }
    }

    private var artistContent: some View {
        Group {
            if let artistList = session.artists.list {
                if let error = artistList.initialLoadError {
                    MacNotice(
                        title: String(localized: "Could not read your library"),
                        advice: nil,
                        error: error,
                        look: .centered,
                        action: error.retryAction {
                            Task { await artistList.loadInitial() }
                        }
                    )
                }
                else if artistList.count?.rows == 0 {
                    LibraryEmptyState(
                        title: "No artists",
                        nothingCredited: "No artist credits in your library"
                    )
                }
                else {
                    MacBrowseSplit {
                        BrowseList(
                            list: artistList,
                            kept: session.artistsScroll
                        ) { index in
                            artistRow(at: index, list: artistList)
                        }
                    } detail: {
                        ArtistDetailPane()
                    }
                    .libraryContentContainer(fullWidth: fullWidth)
                }
            }
            else {
                // The first page is a local read; nothing shows until it lands.
                Color.clear
            }
        }
    }

    private func artistRow(at index: Int, list: ArtistList) -> some View {
        browseRow(list.row(at: index), selectedId: session.selectedArtistId) {
            session.selectArtist($0)
        }
    }

    private func composerRow(at index: Int, list: ComposerList) -> some View {
        browseRow(
            list.row(at: index),
            selectedId: session.selectedComposerId
        ) {
            session.selectComposer($0)
        }
    }

    /// One row of a master list, drawn from the row the list's query
    /// returned at its position; until that row's page loads it is the
    /// loading row and cannot be selected.
    private func browseRow<Summary: BrowseSummaryDisplay & Identifiable>(
        _ summary: Summary?,
        selectedId: String?,
        select: @escaping (String) -> Void
    ) -> some View where Summary.ID == String {
        MacLibraryRowButton(
            picture: summary?.image,
            title: summary?.name,
            selected: summary != nil && selectedId == summary?.id,
            loading: summary == nil,
            action: {
                if let summary {
                    select(summary.id)
                }
            }
        )
    }
}
