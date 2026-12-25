import BaeKit
import SwiftUI

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportGroupHeader`, one shot for each row of its preview.
    public static var macImportGroupHeaderScenes: [ShotScene] {
        [
            component(
                "mac.component.import-group-header.default",
                width: 842,
                height: 28
            ) {
                MacImportGroupHeader(
                    group: BridgeTriageGroup(
                        key: PreviewData.releaseQueueGroupKey,
                        name: "Mara Quill — Field Recordings (1979)",
                        combinable: false
                    ),
                    expanded: true,
                    onSetExpanded: { _ in },
                    onCombine: {}
                )
                .frame(width: 842, height: 28)
            },
            component(
                "mac.component.import-group-header.folded",
                width: 842,
                height: 28
            ) {
                MacImportGroupHeader(
                    group: BridgeTriageGroup(
                        key: PreviewData.releaseQueueGroupKey,
                        name: "Mara Quill — Field Recordings (1979)",
                        combinable: false
                    ),
                    expanded: false,
                    onSetExpanded: { _ in },
                    onCombine: {}
                )
                .frame(width: 842, height: 28)
            },
        ]
    }
}
