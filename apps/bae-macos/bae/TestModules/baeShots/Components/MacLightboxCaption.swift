import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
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
                MacLightboxCaption(label: "front.jpg", discogsLine: nil)
                    .background(Theme.backdrop)
            },
            component(
                "mac.component.lightbox-caption.name-and-discogs-notice",
                width: 560,
                height: 49
            ) {
                MacLightboxCaption(
                    label: "front.jpg",
                    discogsLine: LightboxDiscogsLine(
                        page: PreviewData.record(.discogs, "1").url
                    )
                )
                .background(Theme.backdrop)
            },
        ]
    }
}
