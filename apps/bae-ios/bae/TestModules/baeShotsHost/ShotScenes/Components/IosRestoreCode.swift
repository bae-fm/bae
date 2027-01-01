import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosRestoreCode` hidden, shown, on S3, and kept on a computer.
    static var iosRestoreCodeScenes: [ShotScene] {
        [
            component("ios.component.restore-code.hidden") {
                restoreCode(shown: false, location: BoardSync.iCloud)
            },
            component("ios.component.restore-code.shown") {
                restoreCode(shown: true, location: BoardSync.iCloud)
            },
            component("ios.component.restore-code.s3") {
                restoreCode(shown: false, location: BoardSync.s3)
            },
            component("ios.component.restore-code.kept-on-a-computer") {
                restoreCode(shown: false, location: BoardSync.keptOn)
            },
        ]
    }

    private static func restoreCode(
        shown: Bool,
        location: BridgeStorageLocation
    ) -> some View {
        let share = BoardSync.restoreCode
        return IosRestoreCode(
            groups: shown ? share.code : share.maskedGroups.joined(separator: " "),
            shown: shown,
            location: location,
            onShow: {},
            onHide: {},
            onCopy: {},
            onPrint: {}
        )
    }
}
