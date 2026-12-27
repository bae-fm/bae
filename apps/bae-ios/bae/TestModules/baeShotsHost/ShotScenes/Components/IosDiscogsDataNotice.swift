import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDiscogsDataNotice`, one shot for each row of its preview: on one
    /// line, and wrapped where the width is short.
    static let iosDiscogsDataNoticeScenes: [ShotScene] = [
        component("ios.component.discogs-data-notice.one-line") {
            IosDiscogsDataNotice(page: BoardDetails.discogsPage)
                .frame(width: 300, alignment: .leading)
        },
        component("ios.component.discogs-data-notice.wrapped") {
            IosDiscogsDataNotice(page: BoardDetails.discogsPage)
                .frame(width: 100, alignment: .leading)
        },
    ]
}
