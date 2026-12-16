import BaeKit
import BaeKitServices
import SwiftUI
import UIKit

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosNavBar`: its title inline and large, a page's subject in the bar
    /// as the header scrolls under it, and an action at its end.
    static let iosNavBarScenes: [ShotScene] = [
        component("ios.component.nav-bar.inline-title") {
            IosNavBar(
                Text("Storage"),
                large: false,
                back: Text("Settings"),
                content: .fixed(nil, EmptyView())
            )
        },
        component("ios.component.nav-bar.large-title") {
            IosNavBar(
                Text("Storage"),
                large: true,
                back: Text("Settings"),
                content: .fixed(nil, EmptyView())
            )
        },
        pictured("ios.component.nav-bar.person") {
            subjectBar(
                .picture(ImageContent.libraryImage(BoardArtwork.ref("Juno Vale", type: .artist)))
            )
        },
        pictured("ios.component.nav-bar.album") {
            subjectBar(.cover(ImageContent.libraryImage(BoardArtwork.ref("Juno Vale"))))
        },
        pictured("ios.component.nav-bar.playlist") {
            subjectBar(
                .playlist(
                    .grid(
                        covers: ["Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"]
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
                content: .fixed(nil, IosButton(Text("Edit"), kind: .plain) {})
            )
        },
    ]

    /// The bar over a page whose header is half gone, naming Juno Vale with
    /// `picture`.
    @MainActor
    private static func subjectBar(_ picture: IosLibraryRowArt) -> some View {
        let scroll = IosPageScroll()
        let scrollView = UIScrollView()
        scroll.headerHeight = 100
        scrollView.contentOffset = CGPoint(x: 0, y: 50)
        scroll.scrollView = scrollView
        // The page's scroll view is weak in `scroll`: the scene keeps it
        // until the shot is taken.
        keptScrollViews.append(scrollView)
        return IosNavBar(
            Text("Juno Vale"),
            large: false,
            back: Text("Artists"),
            content: .fixed(
                IosBarSubject(name: "Juno Vale", picture: picture, scroll: scroll),
                EmptyView()
            )
        )
    }

    /// The scroll views of the bars' pages, which stay until the process ends.
    @MainActor
    private static var keptScrollViews: [UIScrollView] = []
}
