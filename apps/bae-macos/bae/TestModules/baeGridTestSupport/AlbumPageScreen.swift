import AppKit
import BaeKitServices
import BaeKitViews
import FakeCore
import MacComponents
import PlaybackPanes
import SwiftUI

@testable import AlbumGrid
@testable import AlbumPage
@testable import MacServices
@testable import bae
@testable import baeAppHost

/// An album's page alone in a window over a fake core, as the grid shows it
/// under the album's card: its reads follow the release the person picks, as
/// the grid's do, and its sheets show over the window.
@MainActor
enum AlbumPageScreen {
    /// Whether the page shows, which a test turns off to close the page as
    /// the grid does, and whether the page has gone.
    @Observable
    final class Shown {
        var isShown = true
        @ObservationIgnored
        fileprivate(set) var hasClosed = false
    }

    /// Opens the page of the album `albumId` over a fake core on `handle`
    /// and runs `body` once the page shows.
    static func open<Result>(
        albumId: String,
        handle: @autoclosure () throws -> FakeAppHandle,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        shown: Shown = Shown(),
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await HarnessWindow.open(
            handle: handle(),
            debounceClock: debounceClock,
            configureWindow: Self.setUp,
            screen: {
                Page(albumId: albumId, shown: shown)
                    .newPlaylistSheet()
                    .sheetStack()
            },
            { run in
                // The grid reads the page of the album the person chose.
                run.target.uiStore.selectAlbum(albumId)
                try await run.settled()
                return try await body(run)
            }
        )
    }

    /// The window as the app's library window, whose alert shows the errors.
    private static func setUp(_ window: NSWindow) {
        window.showOnlyWindowButtons()
        window.identifier = ErrorAlertWindow.main.identifier
    }

    /// The album's page over the reads the grid opens for it, and the
    /// playlists the library view reads for every track's Add to playlist.
    private struct Page: View {
        let albumId: String
        let shown: Shown
        @Environment(Library.self)
        private var library
        @Environment(LibraryProjectionStore.self)
        private var libraryProjections
        @State
        private var reader: AlbumPageReader?

        var body: some View {
            // The window's whole content, which appears before the page.
            Color.clear
                .overlay(alignment: .top) {
                    if let reader, shown.isShown {
                        AlbumDetailView(
                            albumId: albumId,
                            library: library,
                            pageReader: reader
                        )
                        .modifier(AlbumGridPageChoice(read: reader.show))
                        .onDisappear { shown.hasClosed = true }
                    }
                }
                .onAppear { reader = AlbumPageReader(library: library) }
                .onDisappear { reader?.close() }
                .readTask { libraryProjections.activatePlaylists() }
        }
    }
}
