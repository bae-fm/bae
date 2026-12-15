import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSectionHeader`, one shot for each row of its preview.
    public static let macSectionHeaderScenes: [ShotScene] = [
        component(
            "mac.component.section-header.default",
            page: true,
            height: 70
        ) {
            MacSectionHeader(title: "Works")
                .frame(width: 380, alignment: .leading)
        },
        component(
            "mac.component.section-header.count",
            page: true,
            height: 70
        ) {
            MacSectionHeader(title: "Works", count: 2)
                .frame(width: 480, alignment: .leading)
        },
        component(
            "mac.component.section-header.see-all",
            page: true,
            height: 70
        ) {
            MacSectionHeader(title: "Albums", count: 24, onSeeAll: {})
                .frame(width: 480, alignment: .leading)
        },
    ]
}
