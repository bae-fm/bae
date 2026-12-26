import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI
import UIKit

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosNavBar`: its title inline and large, a page's subject in the bar
    /// as the header scrolls under it, and an action at its end.
    static var iosNavBarScenes: [ShotScene] {
        [
            component("ios.component.nav-bar.inline-title") {
                IosNavBar(
                    Text("Storage"),
                    large: false,
                    back: Text("Settings"),
                    content: .fixed(nil, EmptyView()),
                    goBack: LatestAction {}
                )
            },
            component("ios.component.nav-bar.large-title") {
                IosNavBar(
                    Text("Storage"),
                    large: true,
                    back: Text("Settings"),
                    content: .fixed(nil, EmptyView()),
                    goBack: LatestAction {}
                )
            },
            pictured("ios.component.nav-bar.person") {
                subjectBar(
                    .picture(
                        ImageContent.libraryImage(BoardArtwork.ref("Juno Vale", type: .artist))
                    )
                )
            },
            pictured("ios.component.nav-bar.album") {
                subjectBar(.cover(ImageContent.libraryImage(BoardArtwork.ref("Juno Vale"))))
            },
            pictured("ios.component.nav-bar.playlist") {
                subjectBar(
                    .playlist(
                        .grid(
                            covers: [
                                "Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns",
                            ]
                            .map { BoardArtwork.ref($0) }
                        )
                    )
                )
            },
            component("ios.component.nav-bar.no-picture") {
                subjectBar(.none)
            },
            component("ios.component.nav-bar.trailing") {
                IosNavBar(
                    Text("Storage"),
                    large: false,
                    back: Text("Settings"),
                    content: .fixed(nil, IosButton(Text("Edit"), kind: .plain) {}),
                    goBack: LatestAction {}
                )
            },
        ]
    }

    /// The bar over a page whose header is half gone, naming Juno Vale with
    /// `picture`.
    @MainActor
    private static func subjectBar(_ picture: IosLibraryRowArt) -> some View {
        IosNavBar(
            Text("Juno Vale"),
            large: false,
            back: Text("Artists"),
            content: .fixed(
                barSubject("Juno Vale", picture: picture, offset: 50),
                EmptyView()
            ),
            goBack: LatestAction {}
        )
    }
}
