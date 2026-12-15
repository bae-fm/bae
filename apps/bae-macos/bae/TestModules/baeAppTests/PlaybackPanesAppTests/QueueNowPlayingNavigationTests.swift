import AppKit
import BaeKit
import BaeKitServices
import Combine
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Queue now-playing navigation", .serialized)
struct QueueNowPlayingNavigationTests {
    /// The reveal request waiting for a grid to take it: no grid listens in
    /// these tests.
    @MainActor
    private func waitingReveal(in ui: UiStore) async throws -> AlbumReveal? {
        let reveals = CallLog<AlbumReveal>()
        let listening = ui.albumReveals.requests.sink { reveals.record($0) }
        defer { listening.cancel() }
        try await Wait.until { !reveals.all.isEmpty }
        return reveals.all.first
    }

    @MainActor
    @Test(
        "the card reveals the playing track from its art, text, progress, and padding",
        arguments: [
            CGPoint(x: 50, y: 95), CGPoint(x: 150, y: 91),
            CGPoint(x: 180, y: 132), CGPoint(x: 19, y: 70),
        ]
    )
    func cardRevealsTrack(point: CGPoint) async throws {
        let target = try await GridHost.library()
        let ui = target.uiStore
        let store = target.playbackStore
        try await AppHostedWindow.with(
            MacSidePaneContainer(
                initialHoveredEntry: nil,
                onClose: {},
                onInsertTracks: { _, _ in }
            ),
            in: .stores,
            size: NSSize(width: 420, height: 720)
        ) { window, host in
            // The core plays nothing in a run, so the app's own store is
            // given the playing track, and everything the test changed in
            // the app's stores is put back after.
            ui.navigateToImport()
            ui.setLibraryBrowserMode(.artists)
            ui.setSidePanePresented(true)
            play(in: store)
            defer {
                store.apply(.stopped)
                ui.selectAlbum(nil)
                ui.clearSelectedRelease(inAlbum: "playing-album")
                ui.setLibraryBrowserMode(.albums)
                ui.setSidePanePresented(false)
                ui.navigateToLibraryRoot()
            }
            try await SnapshotTestSupport.settle(host)
            let localPoint = CGPoint(
                x: point.x,
                y: host.isFlipped
                    ? point.y : host.bounds.height - point.y
            )
            let windowPoint = host.convert(localPoint, to: nil)
            try HostedInput.click(at: windowPoint, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(ui.activeSection == .library)
            #expect(ui.libraryBrowserMode == .albums)
            #expect(ui.selectedAlbumId == "playing-album")
            #expect(
                try await waitingReveal(in: ui)
                    == AlbumReveal(
                        albumId: "playing-album",
                        trackId: "playing-track"
                    )
            )
            // No release details are loaded: the release comes with the
            // playing track, not from the library's cache.
            #expect(
                ui.selectedReleaseIdByAlbum["playing-album"]
                    == "playing-release"
            )
            #expect(ui.showSidePane)
        }
    }

    private func play(in store: PlaybackStore) {
        store.apply(
            .playing(
                track: BridgeNowPlayingTrack(
                    track: BridgePlayingTrack(
                        trackId: "playing-track",
                        durationMs: 180_000
                    ),
                    display: .library(
                        track: BridgeListedTrack(
                            trackId: "playing-track",
                            display: BridgeTrackDisplay(
                                title: "Track Title",
                                artistLine: .named("Track Artist"),
                                albumId: "playing-album",
                                releaseId: "playing-release",
                                albumTitle: "Album Title",
                                coverImage: nil
                            ),
                            durationClock: .length(ms: 0),
                            durationMs: 0,
                            rating: .hidden
                        )
                    )
                )
            )
        )
    }

    /// Core's value that removes the playing track can arrive after the view
    /// drew Go to Now Playing enabled and before the person chooses it.
    @MainActor
    @Test(
        "going to a track the library no longer holds says something went wrong"
    )
    func goingToARemovedTrackSaysSomethingWentWrong() {
        let ui = UiStore()
        ui.navigateToImport()
        let store = PlaybackStore()
        store.apply(
            .playing(
                track: BridgeNowPlayingTrack(
                    track: BridgePlayingTrack(
                        trackId: "playing-track",
                        durationMs: 180_000
                    ),
                    display: .removed
                )
            )
        )

        let reporter = RecordingBugReporter()

        NowPlayingNavigationAction(
            playbackStore: store,
            uiStore: ui,
            bugReporter: reporter
        )
        .perform()

        #expect(reporter.operations == ["NowPlayingNavigationAction.perform"])

        #expect(ui.activeSection != .library)
        #expect(
            ui.lastError?.line
                == localizedCoreString("core.error.category.internal")
        )
    }
}
