import BaeKit
import BaeKitServices
import SwiftUI
import UIKit

@testable import IosComponents

@testable import ShotsHarness

extension ShotScene {
    /// The component scene `id`, which draws `view` at its preview row's
    /// size.
    static func component<Content: View>(
        _ id: String,
        @ViewBuilder _ view: @escaping @MainActor () -> Content
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) { ShotStage(view()) }
    }

    /// The component scene `id`, which draws `view` at its preview row's
    /// size with the board's pictures, once they have loaded.
    static func pictured<Content: View>(
        _ id: String,
        @ViewBuilder _ view: @escaping @MainActor () -> Content
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            ShotStage(view(), images: BoardArtwork.store())
        }
    }

    /// The subject of a page's bar, `name` with `picture`, whose page has
    /// scrolled `offset` points of a 100 point header.
    @MainActor
    static func barSubject(
        _ name: String,
        picture: IosLibraryRowArt,
        offset: CGFloat
    ) -> IosBarSubject {
        let scroll = IosPageScroll()
        let scrollView = UIScrollView()
        scroll.headerHeight = 100
        scrollView.contentOffset = CGPoint(x: 0, y: offset)
        scroll.scrollView = scrollView
        // The page's scroll view is weak in `scroll`: the scene keeps it
        // until the shot is taken.
        keptScrollViews.append(scrollView)
        return IosBarSubject(name: name, picture: picture, scroll: scroll)
    }

    /// The scroll views of the bars' pages, which stay until the process ends.
    @MainActor
    private static var keptScrollViews: [UIScrollView] = []

    /// The board's picture of `name`, as a view draws it.
    nonisolated static func picture(_ name: String) -> ImageContent {
        .libraryImage(BoardArtwork.ref(name))
    }
}
