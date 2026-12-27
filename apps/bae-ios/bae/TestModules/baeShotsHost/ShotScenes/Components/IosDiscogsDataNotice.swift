import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDiscogsDataNotice`, one shot for each row of its preview: on one
    /// line, wrapped where the width is short, and on the lightbox's dark
    /// ground.
    static let iosDiscogsDataNoticeScenes: [ShotScene] = [
        component("ios.component.discogs-data-notice.one-line") {
            IosDiscogsDataNotice(page: BoardDetails.discogsPage)
                .frame(width: 300, alignment: .leading)
        },
        component("ios.component.discogs-data-notice.wrapped") {
            IosDiscogsDataNotice(page: BoardDetails.discogsPage)
                .frame(width: 100, alignment: .leading)
        },
        component("ios.component.discogs-data-notice.on-the-dark-ground") {
            IosDiscogsDataNotice(page: BoardDetails.discogsPage, onStage: true)
                .frame(width: 300, alignment: .leading)
                .background(Theme.imageViewer)
        },
    ]
}
