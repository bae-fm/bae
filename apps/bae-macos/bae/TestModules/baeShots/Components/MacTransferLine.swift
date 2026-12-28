import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// `MacTransferLine` in the Activity panel's 332pt column.
    public static let macTransferLineScenes: [ShotScene] = [
        transferLine(
            "mac.component.transfer-line.syncing",
            title: "Syncing changes",
            count: nil,
            queue: nil,
            bar: syncingBar(nil)
        ),
        transferLine(
            "mac.component.transfer-line.syncing-counted",
            title: "Syncing changes",
            count: nil,
            queue: nil,
            bar: syncingBar(0.6)
        ),
        transferLine(
            "mac.component.transfer-line.uploading",
            title: "Uploading",
            count: "1 of 3 releases",
            queue: .init(.uploads, paused: false),
            bar: queueBar(0.4)
        ),
        transferLine(
            "mac.component.transfer-line.waiting",
            title: "Uploading",
            count: "Waiting for Wi-Fi",
            queue: .init(.uploads, paused: false),
            bar: queueBar(0.4)
        ),
        transferLine(
            "mac.component.transfer-line.paused",
            title: "Pinning",
            count: "Paused",
            queue: .init(.downloads, paused: true),
            bar: queueBar(0.3)
        ),
        transferLine(
            "mac.component.transfer-line.moving-to-this-mac",
            title: "Moving to This Mac",
            count: "0 of 1 release",
            queue: .init(.downloads, paused: false),
            bar: queueBar(0.2)
        ),
    ]

    /// The Syncing changes line's bar `share` along, or moving with none.
    private static func syncingBar(_ share: Double?) -> MacTransferLine.Bar {
        .followedOrMoving(
            LatestStream.activityBars(
                holding: share.map { [.syncingChanges: $0] } ?? [:]
            )
            .source(for: BridgeActivityLine.syncingChanges.streamKey())
        )
    }

    /// A queue's bar `share` along.
    private static func queueBar(_ share: Double) -> MacTransferLine.Bar {
        .followed(
            LatestStream.activityBars(holding: [.uploads: share])
                .source(for: BridgeActivityLine.uploads.streamKey())
        )
    }

    private static func transferLine(
        _ id: String,
        title: String,
        count: String?,
        queue: MacTransferLine.Queue?,
        bar: MacTransferLine.Bar
    ) -> ShotScene {
        component(id, width: 332, height: 80) {
            MacTransferLine(
                title: title,
                count: count,
                queue: queue,
                bar: bar
            )
            .transferLineStores()
        }
    }
}
