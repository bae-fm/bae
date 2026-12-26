import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import ShotsHarness

extension ShotScene {
    /// `MacDiscogsDataNotice`, one shot for each row of its preview: on one
    /// line, and wrapped where the width is short.
    public static let macDiscogsDataNoticeScenes: [ShotScene] = [
        discogsDataNotice(
            "mac.component.discogs-data-notice.one-line",
            width: 300,
            height: 14
        ),
        discogsDataNotice(
            "mac.component.discogs-data-notice.wrapped",
            width: 100,
            height: 28
        ),
    ]

    private static func discogsDataNotice(
        _ id: String,
        width: CGFloat,
        height: CGFloat
    ) -> ShotScene {
        component(id, width: width, height: height) {
            MacDiscogsDataNotice(page: PreviewData.record(.discogs, "1").url)
        }
    }
}
