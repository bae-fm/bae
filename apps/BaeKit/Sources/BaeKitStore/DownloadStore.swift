import BaeKit
import SwiftUI

/// The streams of how far each release and file has downloaded during a
/// pin or move to This Mac. The stream hands each new value, up to four a
/// second, to the native view drawing that release or file, so arriving bytes
/// run no SwiftUI update. The queue's
/// entries are the Storage Manager inspector's, read for one release in core.
/// Also whether the person paused the download queue, which the Transfers
/// pane and the Settings sidebar read.
@MainActor
@Observable
public class DownloadStore {
    /// The latest share of each file being downloaded to keep whole, by file.
    public nonisolated let fileShares: LatestStream<Double>
    /// The latest share of each file moving to This Mac, by file.
    public nonisolated let moveFileShares: LatestStream<Double>
    /// The latest progress of each downloading release.
    public nonisolated let releaseProgress:
        LatestStream<BridgeDownloadTransferProgress>
    /// The latest progress of each release moving to This Mac.
    public nonisolated let moveToThisDeviceTransfers:
        LatestStream<BridgeMoveToThisDeviceProgress>
    /// Whether the person paused the download queue, as the retained
    /// subscription last said; nil before its first answer.
    public private(set) var downloadsPaused: Bool?

    /// A store whose streams the subscriptions fill, or, for a shot,
    /// streams holding fixed values.
    public init(
        downloadsPaused: Bool? = nil,
        fileShares: LatestStream<Double> = .fileShares(),
        moveFileShares: LatestStream<Double> = .fileShares(),
        releaseProgress: LatestStream<BridgeDownloadTransferProgress> =
            .downloads(),
        moveToThisDeviceTransfers: LatestStream<
            BridgeMoveToThisDeviceProgress
        > =
            .movesToThisDevice()
    ) {
        self.downloadsPaused = downloadsPaused
        self.fileShares = fileShares
        self.moveFileShares = moveFileShares
        self.releaseProgress = releaseProgress
        self.moveToThisDeviceTransfers = moveToThisDeviceTransfers
    }

    public func applyDownloadsPaused(_ paused: Bool) {
        downloadsPaused = paused
    }

    /// The progress of a downloading release, which the stream hands the
    /// native views.
    public nonisolated func downloadProgress(forRelease releaseId: String)
        -> LatestSource<BridgeDownloadTransferProgress>
    {
        releaseProgress.source(for: releaseId)
    }

    /// The progress of a release moving to This Mac, which the stream hands
    /// the native views.
    public nonisolated func moveToThisDeviceProgress(
        forRelease releaseId: String
    )
        -> LatestSource<BridgeMoveToThisDeviceProgress>
    {
        moveToThisDeviceTransfers.source(for: releaseId)
    }

    /// The share a file being downloaded to keep whole has moved, which the
    /// stream hands the native view.
    public nonisolated func fileShare(forFile fileId: String)
        -> LatestSource<Double>
    {
        fileShares.source(for: fileId)
    }
}
