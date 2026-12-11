import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import ShotsHarness

extension ShotScene {
    /// A component's state: `view` in a column `width` points wide, over
    /// the elevated surface the preview draws every component on. A state's
    /// board is its preview row's cell, which holds the component at its top
    /// left with no margin. A `page` state is a preview with no rows, whose
    /// board is the whole page: the page sets the component in by its edge
    /// space, so the frame does too. `height` is room for the state; the
    /// picture's comparison ends at the board's height.
    public static func component<Content: View>(
        _ id: String,
        page: Bool = false,
        width: CGFloat = 380,
        height: CGFloat,
        images: ImageStore? = nil,
        isReady: @escaping @MainActor () -> Bool = { true },
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true },
        @ViewBuilder view: @escaping @MainActor () throws -> Content
    ) -> ShotScene {
        let margin = page ? ThemeSpace.edge : 0
        let size = CGSize(
            width: width + 2 * margin,
            height: height + 2 * margin
        )
        return ShotScene(id: id, size: size, frame: .component) {
            let content = try view()
                .padding(margin)
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .topLeading
                )
                .background(Theme.surfaceElevated)
            // Every view that draws art reads the store from the
            // environment, as the app's window passes it.
            guard let images else {
                return ShotStage(
                    content.environment(ImageStore.stub())
                        .environment(PlaybackStore()),
                    isReady: isReady,
                    isDrawn: isDrawn
                )
            }
            return ShotStage(
                content.environment(images)
                    .environment(PlaybackStore()),
                images: images,
                isReady: isReady,
                isDrawn: isDrawn
            )
        }
    }
}
