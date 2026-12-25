import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacNotice` in each tone and layout.
    public static var macNoticeScenes: [ShotScene] {
        [
            notice("mac.component.notice.neutral", height: 70) {
                MacNotice(
                    title: "This library has no albums yet.",
                    advice: nil,
                    error: nil,
                    tone: .neutral
                )
            },
            notice("mac.component.notice.info", height: 70) {
                MacNotice(
                    title: "A newer version of this release is on Discogs.",
                    advice: nil,
                    error: nil,
                    tone: .info
                )
            },
            notice("mac.component.notice.success", height: 70) {
                MacNotice(
                    title: "Cloud connected.",
                    advice: nil,
                    error: nil,
                    tone: .success
                )
            },
            notice("mac.component.notice.warning", height: 70) {
                MacNotice(
                    title: "Unsent changes will be lost",
                    advice: nil,
                    error: nil,
                    tone: .warning
                )
            },
            notice(
                "mac.component.notice.warning-title-and-subtitle",
                height: 90
            ) {
                MacNotice(
                    title: "Key not checked",
                    advice: "Your key is saved.",
                    error: nil,
                    tone: .warning
                )
            },
            notice(
                "mac.component.notice.warning-title-subtitle-and-action",
                height: 90
            ) {
                MacNotice(
                    title: "Key not checked",
                    advice: "Your key is saved.",
                    error: nil,
                    tone: .warning,
                    action: ErrorAction("Check now", perform: {})
                )
            },
            notice("mac.component.notice.danger", height: 70) {
                MacNotice(
                    title: "Could not reach the cloud.",
                    advice: nil,
                    error: nil
                )
            },
            notice("mac.component.notice.danger-retry", height: 70) {
                MacNotice(
                    title: "Could not reach the cloud.",
                    advice: nil,
                    error: nil,
                    action: ErrorAction(perform: {})
                )
            },
            notice("mac.component.notice.danger-details-and-retry", height: 70)
            {
                MacNotice(
                    title: "Could not reach the cloud.",
                    advice: nil,
                    error: DisplayError(
                        line: "Could not reach the cloud.",
                        detail: "connection refused"
                    ),
                    action: ErrorAction(perform: {})
                )
            },
            notice(
                "mac.component.notice.danger-actions-below-long-text",
                height: 120
            ) {
                MacNotice(
                    title:
                        "Could not reach the cloud. Your changes stay on this device and go up once it is back; nothing is lost in the meantime.",
                    advice: nil,
                    error: DisplayError(
                        line: "Could not reach the cloud.",
                        detail: "connection refused"
                    ),
                    action: ErrorAction(perform: {}),
                    buttons: .below
                )
            },
            notice("mac.component.notice.danger-title-and-subtitle", height: 90)
            {
                MacNotice(
                    title: "bae could not open your library",
                    advice: "Check your connection, then quit and reopen bae.",
                    error: nil
                )
            },
            notice(
                "mac.component.notice.warning-quiet-actions-below",
                height: 90
            ) {
                MacNotice(
                    title: "Dropbox signed this device out.",
                    advice: nil,
                    error: nil,
                    tone: .warning,
                    look: .quiet,
                    action: ErrorAction("Open Sync Settings", perform: {}),
                    buttons: .below,
                    onDismiss: {}
                )
            },
            notice("mac.component.notice.danger-quiet-with", height: 70) {
                MacNotice(
                    title: "Could not close the library",
                    advice: nil,
                    error: nil,
                    look: .quiet,
                    onDismiss: {}
                )
            },
            notice(
                "mac.component.notice.danger-quiet-opens-its-details",
                height: 70
            ) {
                MacNotice(
                    title: "Could not close the library",
                    advice: nil,
                    error: DisplayError(
                        line: "Could not close the library",
                        detail: "database is locked"
                    ),
                    look: .quiet,
                    detailsOpening: .row,
                    onDismiss: {}
                )
            },
            notice(
                "mac.component.notice.danger-centred-a-failed-view",
                height: 130
            ) {
                MacNotice(
                    title: "Could not read your library",
                    advice: nil,
                    error: DisplayError(
                        line: "Could not read your library",
                        detail: "database error"
                    ),
                    look: .centered,
                    action: ErrorAction(perform: {})
                )
            },
            notice(
                "mac.component.notice.danger-centred-with-a-subtitle",
                height: 150
            ) {
                MacNotice(
                    title: "Could not read your library",
                    advice: "Signed out of Dropbox",
                    error: DisplayError(
                        line: "Could not read your library",
                        detail: "database error"
                    ),
                    look: .centered,
                    action: ErrorAction(perform: {})
                )
            },
            notice(
                "mac.component.notice.danger-centred-with-cancel",
                height: 130
            ) {
                MacNotice(
                    title: "Could not read your library",
                    advice: nil,
                    error: DisplayError(
                        line: "Could not read your library",
                        detail: "database error"
                    ),
                    action: ErrorAction(perform: {}),
                    leave: ErrorAction("Cancel", perform: {})
                )
            },
            component("mac.component.notice.stage", width: 842, height: 70) {
                MacNotice(
                    title: "Could not read your library",
                    advice: nil,
                    error: DisplayError(
                        line: "Could not read your library",
                        detail: "database error"
                    ),
                    look: .centeredOnStage,
                    action: ErrorAction(perform: {})
                )
                // The stage notice fills the stage; its board is as tall as its
                // words and buttons.
                .fixedSize(horizontal: false, vertical: true)
                .background(Theme.backdrop)
            },
        ]
    }

    /// One notice, the state `id` names.
    private static func notice(
        _ id: String,
        height: CGFloat,
        notice: @escaping @MainActor () -> MacNotice
    ) -> ShotScene {
        component(id, height: height) {
            notice()
        }
    }
}
