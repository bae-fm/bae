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
        originalNotice("mac.component.original-notice.missing", .missing),
        originalNotice(
            "mac.component.original-notice.several-missing",
            .missing,
            files: 10
        ),
        originalNotice("mac.component.original-notice.changed", .changed),
        originalNotice(
            "mac.component.original-notice.several-changed",
            .changed,
            files: 10
        ),
        originalNotice(
            "mac.component.original-notice.inspector",
            .missing,
            look: .quiet
        ),
    ]

    private static func originalNotice(
        _ id: String,
        _ problem: BridgeOriginalProblem,
        files: UInt32 = 1,
        look: NoticeLook = .filled
    ) -> ShotScene {
        component(id, height: 130) {
            MacOriginalNotice(
                releaseId: "rel-glass-harbor",
                originals: BridgeUnavailableOriginals(
                    problem: problem,
                    fileName: "01 Harbor Lights.flac",
                    files: files
                ),
                look: look
            )
            .environment(StorageReads())
            .environment(UiStore())
        }
    }
}
