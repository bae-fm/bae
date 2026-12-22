import AlbumGrid
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacServices
import SwiftUI

/// The albums view of the Library: the album grid, which places the
/// library's heading above its cards itself, or the heading over what shows
/// in the grid's place. The view reads the album list's state, so the list's
/// answers run this view's body and the grid's, not the whole Library's.
struct MacLibraryAlbums<Heading: View, Grid: View>: View {
    @CountsBody(MacLibraryAlbums.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(\.commandCount)
    private var commandCount
    /// The read Retry started on the failed albums view.
    @State
    private var retryRead = CancellableTaskSlot()

    /// The library's heading, above each view but the grid.
    let heading: Heading
    /// The grid of the list the album slot shows.
    let grid: (AlbumGridSource) -> Grid

    init(
        heading: Heading,
        @ViewBuilder grid: @escaping (AlbumGridSource) -> Grid
    ) {
        self.heading = heading
        self.grid = grid
    }

    /// Starts a Retry's read, counted from the press.
    private var countedRead: CancellableTaskSlot.TaskStart {
        let commandCount = commandCount
        return { UnansweredCommand.task(counting: commandCount, $0) }
    }

    var body: some View {
        Group {
            switch shown {
            case .grid(let albums):
                grid(albums)
            case .inPlace(let inPlace):
                VStack(spacing: 0) {
                    heading
                    content(inPlace)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
        }
        .onDisappear { retryRead.cancel() }
        .countsLayout(countsBody)
    }
}

extension MacLibraryAlbums {
    /// What the albums view shows of the album list.
    private enum Shown {
        case grid(AlbumGridSource)
        case inPlace(InPlace)
    }

    /// What shows in the grid's place, under the library's heading.
    private enum InPlace {
        /// The first page is a local read; nothing shows until it lands.
        case reading
        case failed(AlbumList, DisplayError)
        case empty
    }

    private var shown: Shown {
        guard let albums = session.albums.shown else {
            return .inPlace(.reading)
        }
        if let error = albums.list.initialLoadError {
            return .inPlace(.failed(albums.list, error))
        }
        if albums.list.isEmpty { return .inPlace(.empty) }
        return .grid(albums)
    }

    @ViewBuilder
    private func content(_ inPlace: InPlace) -> some View {
        switch inPlace {
        case .reading:
            Color.clear
        case .failed(let albumList, let error):
            MacNotice(
                title: String(localized: "Could not read your library"),
                advice: nil,
                error: error,
                look: .centered,
                action: error.retryAction {
                    retryRead.replace(starting: countedRead) {
                        await albumList.loadInitial()
                    }
                }
            )
        case .empty:
            LibraryEmptyState(title: "No albums")
                // The last album left the list with no grid to see it go,
                // so no album stays open.
                .onAppear {
                    uiStore.closeAlbumDetail()
                    session.albumGrid.closeDetail()
                }
        }
    }
}
