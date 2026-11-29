import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosLibraryScreen` on Albums holding the preview's slot, under the
    /// status bar: with the boards' track in the bar, with each look of the
    /// Activity button, with nothing played, playing on a receiver, waiting
    /// on storage, for a track with no cover, and with Search open, empty
    /// and with typed text.
    static let iosLibraryScreenScenes: [ShotScene] = [
        libraryScreen("ios.component.library-screen.default"),
        libraryScreen("ios.component.library-screen.activity", activity: .attention),
        libraryScreen("ios.component.library-screen.activity-moving", activity: .moving),
        libraryScreen("ios.component.library-screen.activity-paused", activity: .paused),
        libraryScreen("ios.component.library-screen.nothing-playing", track: nil),
        libraryScreen(
            "ios.component.library-screen.casting",
            track: .boardTrack(casting: "Living Room")
        ),
        libraryScreen("ios.component.library-screen.waiting", waiting: true),
        libraryScreen("ios.component.library-screen.no-cover", track: .boardTrack(cover: false)),
        libraryScreen("ios.component.library-screen.searching", search: ""),
        libraryScreen("ios.component.library-screen.searching-typed", search: "low tide"),
    ]

    private static func libraryScreen(
        _ id: String,
        activity: IosActivityState? = nil,
        track: IosNowPlayingBarTrack? = .boardTrack(),
        waiting: Bool = false,
        search: String? = nil
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let images = BoardArtwork.store()
            return try ShotStage(
                underStatusBar:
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
                        // The person's picture, as the library's bar draws
                        // Ana's: her initial, with no picture.
                        Avatar(initials: "A", picture: nil, size: 32)
                            .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                    } viewMenu: {
                        EmptyView()
                    } content: {
                        PreviewSlot("Content")
                    } nowPlaying: {
                        if let track {
                            nowPlayingBar(track, waiting: waiting)
                        }
                    }
                    .environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        }
    }
}
