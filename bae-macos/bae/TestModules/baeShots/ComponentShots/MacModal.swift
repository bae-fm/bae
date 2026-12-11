import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacModal`, one shot for each row of its preview.
    public static let macModalScenes: [ShotScene] = [
        component("mac.component.modal.default", width: 1_000, height: 260) {
            MacModal(onDismiss: {}) {
                MacModalHeader(title: "Storage") {
                    MacButton("Done") {}
                }
                .frame(width: 360, height: 200, alignment: .top)
            }
            .frame(height: 260)
        }
    ]
}
