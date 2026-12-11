import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// `MacStorageFooter`: the count and total alone, with the three queues
    /// moving, and with two held back. An export has no rate in the app: its
    /// queue counts the percent written, where the component says
    /// "18 MB/s".
    public static let macStorageFooterScenes: [ShotScene] = [
        storageFooter(
            "mac.component.storage-footer.releases-only",
            queues: PreviewData.PreviewStorageQueues(
                uploads: nil,
                downloads: nil,
                outputs: nil
            )
        ),
        storageFooter(
            "mac.component.storage-footer.queues-moving",
            queues: PreviewData.PreviewStorageQueues(
                uploads: BridgeUploadQueueRun(wait: nil),
                downloads: BridgeReleaseQueueRun(
                    wait: nil,
                    active: "rel-row-1"
                ),
                outputs: BridgeReleaseQueueRun(wait: nil, active: "rel-row-2")
            )
        ),
        storageFooter(
            "mac.component.storage-footer.queues-held",
            queues: PreviewData.PreviewStorageQueues(
                uploads: BridgeUploadQueueRun(wait: .offline),
                downloads: BridgeReleaseQueueRun(wait: .paused, active: nil),
                outputs: nil
            )
        ),
    ]

    /// `MacStorageFooter` over the board's twelve releases, whose sizes sum to
    /// 4.8 GB, with the
    /// transfer queues `queues` names and the streams their rates read:
    /// uploads at 6.4 MB/s, pins at 3.1 MB/s and exports 42 percent written.
    private static func storageFooter(
        _ id: String,
        queues: PreviewData.PreviewStorageQueues
    ) -> ShotScene {
        ShotScene(
            id: id,
            size: CGSize(width: 842, height: 40)
        ) {
            let fixture = StorageManagerPreviewFixture(
                rows: boardStorageRows,
                outputs: [],
                queues: queues
            )
            let footer = ShotStorageList(store: fixture.storageManagerStore) {
                store,
                list in
                MacStorageFooter(
                    list: list,
                    totalSize: boardStorageRows.reduce(UInt64(0)) {
                        $0 + $1.release.totalSize
                    },
                    uploadQueue: store.uploadQueue,
                    downloadQueue: store.downloadQueue,
                    outputQueue: store.outputQueue
                )
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            .background(Theme.surfaceElevated)
            let streams = BoardTransferStreams(
                pinning: "rel-row-1",
                exporting: "rel-row-2"
            )
            return ShotStage(
                fixture.environment(
                    of: footer,
                    downloads: streams.downloads,
                    outputs: streams.outputs,
                    outbox: streams.outbox
                )
            ) {
                let store = fixture.storageManagerStore
                return store.list?.count != nil
                    && store.uploadQueue == queues.uploads
                    && store.downloadQueue == queues.downloads
                    && store.outputQueue == queues.outputs
            }
        }
    }
}
