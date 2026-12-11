import BaeKit
import BaeKitServices
import SwiftUI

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

    /// The board's picture of `name`, as a view draws it.
    nonisolated static func picture(_ name: String) -> ImageContent {
        .libraryImage(BoardArtwork.ref(name))
    }
}
