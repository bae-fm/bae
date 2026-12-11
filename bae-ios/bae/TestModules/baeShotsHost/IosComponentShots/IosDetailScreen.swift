import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDetailScreen` holding the preview's slot, with the boards' track
    /// in the bar: between the status bar and the home indicator, with More
    /// at the bar's end, and on the whole screen with the keyboard up.
    static let iosDetailScreenScenes: [ShotScene] = [
        ShotScene(id: "ios.component.detail-screen.default", frame: .component) {
            let images = BoardArtwork.store()
            return try ShotStage(
                asScreen: detailScreen(menu: false).environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        },
        ShotScene(id: "ios.component.detail-screen.menu", frame: .component) {
            let images = BoardArtwork.store()
            return try ShotStage(
                asScreen: detailScreen(menu: true).environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        },
        // The whole screen, which the system fits above its keyboard once
        // the field in the slot has the focus.
        ShotScene(id: "ios.component.detail-screen.keyboard") {
            let images = BoardArtwork.store()
            return ShotStage(
                focusing: detailScreen(menu: false, editable: true)
                    .environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        },
    ]

    private static func detailScreen(menu: Bool, editable: Bool = false) -> some View {
        IosDetailScreen(back: Text("Albums")) {
            if menu {
                IosMoreMenu {
                    Button("Edit artist…") {}
                }
            }
        } content: {
            if editable {
                PreviewSlot("Content", editable: true).shotFocused()
            }
            else {
                PreviewSlot("Content")
            }
        } nowPlaying: {
            nowPlayingBar(.boardTrack())
        }
    }
}
