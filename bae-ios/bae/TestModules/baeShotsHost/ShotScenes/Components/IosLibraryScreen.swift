import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosLibraryScreen` on Albums holding the preview's slot, between the
    /// status bar and the home indicator: with the boards' track in the bar,
    /// with each look of the Activity button, with nothing played, playing
    /// on a receiver, waiting on storage, and for a track with no cover; and
    /// on the whole screen with the keyboard up, for Search open on typed
    /// text and for a field in the slot, and with the number pad up for a
    /// field of digits in the slot.
    static let iosLibraryScreenScenes: [ShotScene] = [
        libraryScreen("ios.component.library-screen.default"),
        libraryScreen(
            "ios.component.library-screen.activity",
            activity: IosActivityState(needsAttention: true)
        ),
        libraryScreen(
            "ios.component.library-screen.activity-moving",
            activity: IosActivityState(queue: .moving)
        ),
        libraryScreen(
            "ios.component.library-screen.activity-paused",
            activity: IosActivityState(queue: .paused)
        ),
        libraryScreen("ios.component.library-screen.nothing-playing", track: nil),
        libraryScreen(
            "ios.component.library-screen.casting",
            track: .boardTrack(casting: "Living Room")
        ),
        libraryScreen("ios.component.library-screen.waiting", waiting: true),
        libraryScreen("ios.component.library-screen.no-cover", track: .boardTrack(cover: false)),
        // The whole screen, which the system fits above its keyboard once
        // the open search field, or the field in the slot, has the focus.
        ShotScene(id: "ios.component.library-screen.searching-typed") {
            let images = BoardArtwork.store()
            return ShotStage(
                focusing: libraryScreen(search: "low tide").environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        },
        ShotScene(id: "ios.component.library-screen.keyboard") {
            let images = BoardArtwork.store()
            return ShotStage(
                focusing: libraryScreen(editable: .default).environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        },
        ShotScene(id: "ios.component.library-screen.keyboard-digits") {
            let images = BoardArtwork.store()
            return ShotStage(
                focusing: libraryScreen(editable: .numberPad).environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        },
    ]

    private static func libraryScreen(
        _ id: String,
        activity: IosActivityState? = nil,
        track: IosNowPlayingBarTrack? = .boardTrack(),
        waiting: Bool = false
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let images = BoardArtwork.store()
            return try ShotStage(
                asScreen: libraryScreen(activity: activity, track: track, waiting: waiting)
                    .environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        }
    }

    private static func libraryScreen(
        activity: IosActivityState? = nil,
        track: IosNowPlayingBarTrack? = .boardTrack(),
        waiting: Bool = false,
        search: String? = nil,
        editable keyboard: UIKeyboardType? = nil
    ) -> some View {
        IosLibraryScreen(
            Text("Albums"),
            searching: .constant(search != nil),
            searchText: .constant(search ?? "")
        ) {
            if let activity {
                IosActivityButton(activity) {}
            }
            IosMoreMenu {
                Button("Libraries") {}
            }
            // The person's picture, as the library's bar draws Ana's: her
            // initial, with no picture.
            IosPersonMenuButton(initials: "A", picture: nil) {
                Button("History") {}
            }
        } viewMenu: {
            EmptyView()
        } content: {
            if let keyboard {
                PreviewSlot("Content", editable: true)
                    .keyboardType(keyboard)
                    .shotFocused()
            }
            else {
                PreviewSlot("Content")
            }
        } nowPlaying: {
            if let track {
                nowPlayingBar(track, waiting: waiting)
            }
        }
    }
}
