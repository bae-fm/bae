import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosActivity`: with nothing to show; a problem under the preview's
    /// slot; sync's own problem; syncing, uploading and pinning; and
    /// pinning paused.
    static let iosActivityScenes: [ShotScene] = [
        component("ios.component.activity.up-to-date") {
            IosActivity {
                EmptyView()
            } transfers: {
                EmptyView()
            }
        },
        component("ios.component.activity.problems") {
            IosActivity {
                PreviewSlot("Content")
                problem("Could not read sync status", tone: .danger)
            } transfers: {
                EmptyView()
            }
        },
        component("ios.component.activity.attention") {
            IosActivity {
                problem(
                    "Sync is paused",
                    tone: .warning,
                    primary: IosNoticeButton(
                        label: Text(verbatim: localizedCoreString("core.activity.open_settings"))
                    ) {}
                )
            } transfers: {
                EmptyView()
            }
        },
        component("ios.component.activity.transfers") {
            IosActivity {
                EmptyView()
            } transfers: {
                IosTransferLine(
                    label: localizedCoreString("core.activity.syncing"),
                    progress: .indeterminate
                )
                transfer(
                    "core.activity.uploading",
                    count: BridgeTransferBatch(done: 1, total: 3).text,
                    share: 0.4
                )
                transfer(
                    "core.activity.pinning",
                    count: BridgeTransferBatch(done: 2, total: 5).text,
                    share: 0.3,
                    pause: IosTransferPause(paused: false) {},
                    onOpen: {}
                )
            }
        },
        component("ios.component.activity.pinning-paused") {
            IosActivity {
                EmptyView()
            } transfers: {
                transfer(
                    "core.activity.pinning",
                    count: BridgeQueueWait.paused.text,
                    share: 0.3,
                    pause: IosTransferPause(paused: true) {},
                    onOpen: {}
                )
            }
        },
    ]

    /// A problem's row, as the Activity sheet lists one: quiet, with ×.
    private static func problem(
        _ title: String,
        tone: StatusTone,
        primary: IosNoticeButton? = nil
    ) -> IosNotice {
        IosNotice(
            Text(verbatim: title),
            tone: tone,
            look: .quiet,
            primary: primary,
            onDismiss: {},
            onOpen: {}
        )
    }

    /// The transfer line `key` names, its batch `share` done.
    private static func transfer(
        _ key: String,
        count: String,
        share: Double,
        pause: IosTransferPause? = nil,
        onOpen: (() -> Void)? = nil
    ) -> IosTransferLine {
        IosTransferLine(
            label: localizedCoreString(key),
            progress: .counted(count: count, bar: transferBar(share), pause: pause),
            onOpen: onOpen
        )
    }
}
