import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosRestoreCode` hidden, shown, and on S3.
    static var iosRestoreCodeScenes: [ShotScene] {
        [
            component("ios.component.restore-code.hidden") {
                restoreCode(shown: false, s3: false)
            },
            component("ios.component.restore-code.shown") {
                restoreCode(shown: true, s3: false)
            },
            component("ios.component.restore-code.s3") {
                restoreCode(shown: false, s3: true)
            },
        ]
    }

    private static func restoreCode(shown: Bool, s3: Bool) -> some View {
        let share = BoardSync.restoreCode
        return IosRestoreCode(
            groups: shown ? share.code : share.maskedGroups.joined(separator: " "),
            shown: shown,
            s3: s3,
            onShow: {},
            onHide: {},
            onCopy: {},
            onPrint: {}
        )
    }
}
