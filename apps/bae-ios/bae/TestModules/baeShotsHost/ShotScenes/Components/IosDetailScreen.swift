import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import IosComponents
@testable import IosServices
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDetailScreen` holding the preview's slot, with the boards' track
    /// in the bar: between the status bar and the home indicator, with More
    /// at the bar's end, with a person in the bar, scrolled to the end, and
    /// on the whole screen with the keyboard up.
    static var iosDetailScreenScenes: [ShotScene] {
        [
            ShotScene(id: "ios.component.detail-screen.default", frame: .component) {
                let images = BoardArtwork.store()
                return ShotStage(
                    asScreen: detailScreen(menu: false).environment(images),
                    isReady: { images.unansweredImages == 0 }
                )
            },
            ShotScene(id: "ios.component.detail-screen.menu", frame: .component) {
                let images = BoardArtwork.store()
                return ShotStage(
                    asScreen: detailScreen(menu: true).environment(images),
                    isReady: { images.unansweredImages == 0 }
                )
            },
            // A person's page scrolled until its header is gone: their picture
            // and name in the bar at full strength.
            ShotScene(id: "ios.component.detail-screen.person-in-the-bar", frame: .component) {
                let images = BoardArtwork.store()
                return ShotStage(
                    asScreen: detailScreen(
                        menu: false,
                        subject: barSubject(
                            "Juno Vale",
                            picture: .picture(
                                ImageContent.libraryImage(
                                    BoardArtwork.ref("Juno Vale", type: .artist)
                                )
                            ),
                            offset: 0
                        ),
                        tall: true
                    )
                    .environment(images)
                    // The bar's anchor reads these, to report a page it cannot scroll.
                    .environment(BugReports(CoreBugReporter()))
                    .environment(SessionMessages()),
                    isReady: { images.unansweredImages == 0 },
                    isDrawn: { $0.hasScrolled(to: 100) }
                )
            },
            ShotScene(id: "ios.component.detail-screen.scrolled", frame: .component) {
                let images = BoardArtwork.store()
                return ShotStage(
                    asScreen: detailScreen(menu: false, scrolled: true).environment(images),
                    isReady: { images.unansweredImages == 0 },
                    isDrawn: { $0.pageScrolled(by: .infinity) }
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
    }

    private static func detailScreen(
        menu: Bool,
        editable: Bool = false,
        subject: IosBarSubject? = nil,
        tall: Bool = false,
        scrolled: Bool = false
    ) -> some View {
        IosDetailScreen(back: Text("Albums"), subject: subject) {
            if menu {
                IosMoreMenu {
                    Button("Edit artist…") {}
                }
            }
        } content: {
            if editable {
                PreviewSlot("Content", editable: true).shotFocused()
            }
            else if scrolled {
                PreviewSlot("Content").padding(.top, 520)
            }
            else if tall {
                // Content that scrolls, for a page whose header scrolls away.
                PreviewSlot("Content").frame(height: 1_500, alignment: .top)
            }
            else {
                PreviewSlot("Content")
            }
        } nowPlaying: {
            nowPlayingBar(.boardTrack()).iosMiniPlayerMargins()
        }
    }
}
