import BaeKit
import BaeKitServices
import SwiftUI

@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// `MacOriginalNotice`: an original that is missing, several that are, one
    /// that changed and several that did, as the Storage sheet shows them, and
    /// one in the inspector.
    public static let macOriginalNoticeScenes: [ShotScene] = [
        originalNotice(
            "mac.component.original-notice.one-file-missing",
            .missing
        ),
        originalNotice(
            "mac.component.original-notice.several-missing",
            .missing,
            files: 10
        ),
        originalNotice(
            "mac.component.original-notice.one-file-changed",
            .changed
        ),
        originalNotice(
            "mac.component.original-notice.several-changed",
            .changed,
            files: 10
        ),
        originalNotice(
            "mac.component.original-notice.in-the-inspector",
            .missing,
            place: .inspector
        ),
    ]

    private static func originalNotice(
        _ id: String,
        _ problem: BridgeOriginalProblem,
        files: UInt32 = 1,
        place: MacOriginalNotice.Place = .storageSheet
    ) -> ShotScene {
        component(id, height: 130) {
            MacOriginalNotice(
                releaseId: "rel-glass-harbor",
                originals: BridgeUnavailableOriginals(
                    problem: problem,
                    fileName: "01 Harbor Lights.flac",
                    files: files
                ),
                place: place
            )
            .environment(StorageReads())
            .environment(UiStore())
        }
    }
}
