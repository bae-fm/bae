import BaeKitServices
import BaeKitViews
import Combine
import FakeCore
import NowPlaying
import PlaybackPanes
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport

/// The playback panes as the main window lays them out, with an empty space
/// in place of the title bar and the library: the side pane, while it is
/// open, and the now-playing bar along the bottom. The playlists' reads open
/// with the window, as the main window's Library screen opens them.
struct PlaybackPanesScreen: View {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections

    var body: some View {
        let uiStore = uiStore
        MacMainWindow(
            showSidePane: { uiStore.showSidePane },
            titleBar: { EmptyView() },
            content: { Color.clear },
            queuePanel: {
                MacSidePaneContainer(
                    initialHoveredEntry: nil,
                    onClose: { uiStore.setSidePanePresented(false) },
                    onInsertTracks: { _, _ in
                        Issue.record(
                            "A playback test drops no tracks on the queue"
                        )
                    }
                )
            },
            nowPlayingBar: {
                MacNowPlayingBarContainer(onDropToQueue: { _ in
                    Issue.record("A playback test drops no tracks on the bar")
                })
            }
        )
        .readTask { libraryProjections.activatePlaylists() }
    }
}

/// The requests to show an album that the window's navigations send, such as
/// Go to Now Playing. The main window's album grid takes them; in the
/// playback panes' window the test does.
@MainActor
final class RecordedReveals {
    private let log = CallLog<AlbumReveal>()
    private let listening: AnyCancellable

    init(of uiStore: UiStore) {
        let log = log
        listening = uiStore.albumReveals.requests.sink { log.record($0) }
    }

    /// The requests sent since the test started listening.
    var all: [AlbumReveal] { log.all }

    /// Returns once a request arrived, and expects `reveal` to be the one
    /// request sent.
    func expect(_ reveal: AlbumReveal) async throws {
        let log = log
        try await Wait.until("the request to show \(reveal.albumId)") {
            !log.all.isEmpty
        }
        #expect(log.all == [reveal])
    }
}
