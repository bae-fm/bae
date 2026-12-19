import BaeKit
import Foundation

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
    /// The queues the board's footer shows: the files being uploaded, held
    /// back by `uploadsWait`, and the release `pinning` being pinned, with no
    /// export.
    static func boardStorageQueues(
        pinning: String,
        uploadsWait: BridgeUploadQueueWait? = nil
    ) -> PreviewData.PreviewStorageQueues {
        PreviewData.PreviewStorageQueues(
            uploads: BridgeUploadQueueRun(wait: uploadsWait),
            downloads: BridgeReleaseQueueRun(wait: nil, active: pinning),
            outputs: nil
        )
    }
}
