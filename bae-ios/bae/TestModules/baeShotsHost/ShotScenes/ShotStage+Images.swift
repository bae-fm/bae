import BaeKit
import BaeKitServices
import SwiftUI

@testable import ShotsHarness

extension ShotStage {
    /// `view`, whose pictures come from `images`, which it reads from the
    /// environment as the app's views read the app's store. The stage is
    /// ready once the store has handed back every image asked of it,
    /// decoded or failed.
    init(_ view: some View, images: ImageStore) {
        self.init(
            view.environment(images),
            isReady: { images.unansweredImages == 0 }
        )
    }
}
