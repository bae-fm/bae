import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
    /// `MacDiscogsDataNotice`, one shot for each row of its preview: on one
    /// line, wrapped where the width is short, under the pointer, and on the
    /// dark ground.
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
        discogsDataNotice(
            "mac.component.discogs-data-notice.hover",
            width: 300,
            height: 14,
            hover: true
        ),
        discogsDataNotice(
            "mac.component.discogs-data-notice.on-the-dark-ground",
            width: 300,
            height: 14,
            onStage: true
        ),
    ]

    private static func discogsDataNotice(
        _ id: String,
        width: CGFloat,
        height: CGFloat,
        onStage: Bool = false,
        hover: Bool = false
    ) -> ShotScene {
        component(id, width: width, height: height) {
            MacDiscogsDataNotice(
                page: PreviewData.record(.discogs, "1").url,
                onStage: onStage,
                drawsHover: hover
            )
            // The stage is wider than the narrowest row, so the row's width
            // is set on the view, where the notice wraps at it.
            .frame(width: width, alignment: .leading)
            .background(onStage ? Theme.backdrop : .clear)
        }
    }
}
