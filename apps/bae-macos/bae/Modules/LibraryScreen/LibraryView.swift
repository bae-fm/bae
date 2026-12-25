import AlbumGrid
import AlbumPage
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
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
    @Environment(\.commandCount)
    private var commandCount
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
    /// The read of what the last Play of albums plays, which another such
    /// Play cancels. Leaving the Library does not: the person asked to play.
    @State
    private var playTask = CancellableTaskSlot()

    /// Draw the open album's help tag of Not on this device, which a shot
    /// cannot get from the system.
    private let showsUnplayableHelp: Bool

    public init(showsUnplayableHelp: Bool = false) {
        self.showsUnplayableHelp = showsUnplayableHelp
    }

    public var body: some View {
        VStack(spacing: 0) {
            if !showsAlbums {
                libraryHeader
            }
            Group {
                if let page = uiStore.libraryPages.last {
                    pageContent(page)
                }
                else {
                    switch uiStore.libraryBrowserMode {
                    case .albums:
                        MacLibraryAlbums(heading: libraryHeader) {
                            albumGrid($0)
                        }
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
        playTask.replace(counting: commandCount) {
            do {
                let releaseIds = try await order.releaseIds(
                    albumIds,
                    in: library
                )
                try Task.checkCancellation()
                playback.playReleases(releaseIds)
            }
            catch {
                guard !Task.isCancelled else { return }
                uiStore.showError(error)
            }
        }
    }

    /// Delete the album `albumId`; a failure leaves the album in the grid
    /// and says why.
    private func deleteAlbum(_ albumId: String) {
        let library = library
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await library.albumWrites.deleteAlbum(albumId)
            }
            catch {
                uiStore.showDeleteFailure(error)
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

    /// Whether the Library shows the albums view, which places the heading
    /// itself.
    private var showsAlbums: Bool {
        uiStore.libraryPages.isEmpty && uiStore.libraryBrowserMode == .albums
    }

    /// The header above every page but the album grid, in the library's
    /// capped column.
    private var libraryHeader: some View {
        let fullWidth = fullWidth
        return HeadingInsetLayout(inset: { width in
            bridgeAlbumGridColumns(width: width, fullWidth: fullWidth)
                .leadingInset
        }) {
            MacLibraryHeadingContainer(
                controls: AnyView(headingControls),
                scrolls: pageScrolls
            )
        }
        .frame(maxWidth: .infinity)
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

    /// The grid of the album list `albums`.
    private func albumGrid(_ albums: AlbumGridSource) -> some View {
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
            heading: .full(
                back: nil,
                controls: AnyView(headingControls)
            ),
            expansionContent: { albumId, reader in
                AlbumDetailView(
                    albumId: albumId,
                    library: library,
                    pageReader: reader,
                    showsUnplayableHelp: showsUnplayableHelp
                )
                .equatable()
            }
        )
        .deleteAlbumConfirmation(
            albumId: $albumIdPendingDelete,
            onDelete: deleteAlbum
        )
    }

    /// The page that fills the Library, in place of what it showed.
    private func pageContent(_ page: LibraryPage) -> some View {
        MacLibraryPage(besideList: false) {
            switch page {
            case .person(let personId):
                MacPersonPage(personId: personId)
            case .work(let workId):
                MacLibraryWork(workId: workId)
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
                            UnansweredCommand.task(
                                counting: commandCount
                            ) { await composerList.loadInitial() }
                        }
                    )
                }
                else if composerList.isEmpty {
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
                        MacLibraryComposersDetail()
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
                            UnansweredCommand.task(
                                counting: commandCount
                            ) { await artistList.loadInitial() }
                        }
                    )
                }
                else if artistList.isEmpty {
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
                        MacLibraryArtistsDetail()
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
