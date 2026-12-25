import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacRecordLinks`, the catalogs a release is described by: two and seven
    /// that wrap. The buttons row is a release card's, whose own shots draw it.
    public static var macRecordLinksScenes: [ShotScene] {
        [
            component("mac.component.record-links.two-catalogs", height: 50) {
                MacRecordLinks(records: PreviewData.releaseRecordsPair)
                    .frame(width: 380, alignment: .leading)
            },
            component("mac.component.record-links.wrapped", height: 90) {
                MacRecordLinks(
                    records: Array(
                        PreviewData.releaseRecordsEveryCatalog.prefix(7)
                    )
                )
                .frame(width: 300, alignment: .leading)
            },
        ]
    }
}
