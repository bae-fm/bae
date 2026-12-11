import BaeKit
import Foundation

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
    /// The queues the board's footer shows: the files being uploaded and the
    /// release `pinning` being pinned, with no export.
    static func boardStorageQueues(pinning: String)
        -> PreviewData.PreviewStorageQueues
    {
        PreviewData.PreviewStorageQueues(
            uploads: BridgeUploadQueueRun(wait: nil),
            downloads: BridgeReleaseQueueRun(wait: nil, active: pinning),
            outputs: nil
        )
    }
}
