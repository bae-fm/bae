import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacLightboxCaption`, one shot for each row of its preview.
    public static var macLightboxCaptionScenes: [ShotScene] {
        [
            component(
                "mac.component.lightbox-caption.name",
                width: 560,
                height: 32
            ) {
                MacLightboxCaption(label: "front.jpg")
                    .background(Theme.backdrop)
            }
        ]
    }
}
