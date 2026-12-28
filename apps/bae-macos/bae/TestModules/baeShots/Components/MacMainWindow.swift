import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import NowPlaying
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// `MacMainWindow` around an empty section, where the preview draws a
    /// slot, drawn inactive in its Inactive row, with "Low Tide Hours" playing 1:42 into 5:03 or nothing played, and
    /// nothing in the Activity button unless `activity` gives it something to
    /// show. With `waitsOnStorage`, the track waits on a download and the bar
    /// draws the waiting arc. With `queueOpen`, the queue is open and the bar
    /// draws its Queue button active.
    public static let macMainWindowScenes: [ShotScene] = [
        ShotScene(
            id: "mac.component.main-window.library",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(section: .library, playing: true)
        },
        ShotScene(
            id: "mac.component.main-window.import",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(section: .importing, playing: true)
        },
        ShotScene(
            id: "mac.component.main-window.inactive",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden, inactive: true)
        ) {
            mainWindow(section: .library, playing: true)
        },
        ShotScene(
            id: "mac.component.main-window.nothing-played",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(section: .library, playing: false)
        },
        ShotScene(
            id: "mac.component.main-window.queue-open",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(section: .library, playing: true, queueOpen: true)
        },
        ShotScene(
            id: "mac.component.main-window.search-focused",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(
                section: .library,
                playing: true,
                searchFocused: true
            )
        },
        ShotScene(
            id: "mac.component.main-window.sync-attention",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(
                section: .library,
                playing: true,
                activity: attentionActivity
            )
        },
        ShotScene(
            id: "mac.component.main-window.sync-moving",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(
                section: .library,
                playing: true,
                activity: movingActivity
            )
        },
        ShotScene(
            id: "mac.component.main-window.sync-paused",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(
                section: .library,
                playing: true,
                activity: pausedActivity
            )
        },
        ShotScene(
            id: "mac.component.main-window.track-no-cover",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(section: .library, playing: true, hasCover: false)
        },
        ShotScene(
            id: "mac.component.main-window.waiting",
            size: CGSize(width: 1100, height: 520),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            mainWindow(section: .library, playing: true, waitsOnStorage: true)
        },
    ]

    /// The main window on `section`, 1100 by 520 as the preview draws it,
    /// with nothing in the space the section fills.
    @MainActor
    private static func mainWindow(
        section: MainSection,
        playing: Bool,
        waitsOnStorage: Bool = false,
        hasCover: Bool = true,
        activity: ActivityShot? = nil,
        searchFocused: Bool = false,
        queueOpen: Bool = false
    ) -> ShotStage {
        let uiStore = storeShowing(section)
        if queueOpen { uiStore.openSidePane(.queue) }
        let backing = boardLibraryBacking(uiStore: uiStore)
        let images = coverGalleryImages()
        let measurements = TitleBarMeasurements()
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: playing
                    ? boardPlayback(
                        waitsOnStorage: waitsOnStorage,
                        hasCover: hasCover
                    )
                    : nothingPlayed(),
                images: images,
                syncActivity: activityStore(
                    activity,
                    bars: [.uploads: 0.49]
                ),
                size: CGSize(width: 1100, height: 520),
                window: AnyView(
                    // The board draws the window around the section with no
                    // side pane, open queue or not.
                    MacMainWindow(showSidePane: { false }) {
                        MacTitleBar(
                            search: TitleBarSearch(),
                            measurements: measurements
                        )
                    } content: {
                        // The slot the preview draws for the section, with the
                        // margin its slots have.
                        PreviewSlot("The section’s content")
                            .padding(ThemeSpace.group)
                            .frame(maxHeight: .infinity, alignment: .top)
                    } sidePane: {
                        EmptyView()
                    } nowPlayingBar: {
                        MacNowPlayingBarContainer(onDropToQueue: { _ in })
                    }
                )
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
        } isDrawn: { host in
            // A window that becomes key gives its first field the keyboard,
            // which draws the search field focused: every board but the
            // focused one draws it at rest.
            if !searchFocused { host.window?.makeFirstResponder(nil) }
            return true
        }
    }

    /// A store with nothing played and the settings core always reports: the
    /// bar draws its Repeat, Mute and Volume.
    @MainActor
    private static func nothingPlayed() -> PlaybackStore {
        let store = PlaybackStore()
        store.showSettings(volume: 0.7, isMuted: false, repeatMode: .off)
        return store
    }
}
