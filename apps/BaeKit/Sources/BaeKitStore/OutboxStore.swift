import BaeKit
import SwiftUI

/// Whether uploads are paused, which the pause control reads, and the
/// streams of how far and how fast the uploads go. The retained subscription
/// lands the pause each time it changes. What of a release waits to upload is
/// its row's `upload`, read with the row. The stream hands each release's,
/// each file's and the total's new values, up to four a second, to the native
/// view drawing one, so moving bytes run no SwiftUI update.
@MainActor
@Observable
public class OutboxStore {
    /// Whether the person paused uploads, as the retained subscription last
    /// said.
    public private(set) var uploadsPaused: Bool
    /// The latest share of each file being sent, by file.
    public nonisolated let fileShares: LatestStream<Double>
    /// The latest transfer of each release with files being sent.
    public nonisolated let releaseProgress:
        LatestStream<BridgeReleaseUploadTransfer>
    /// The files being sent together while any is.
    public nonisolated let filesBeingSent: LatestStream<BridgeUploadTransfer>

    /// A store whose streams the subscriptions fill, or, for a shot,
    /// streams holding fixed values.
    public init(
        uploadsPaused: Bool,
        fileShares: LatestStream<Double> = .fileShares(),
        releaseProgress: LatestStream<BridgeReleaseUploadTransfer> =
            .releaseUploads(),
        filesBeingSent: LatestStream<BridgeUploadTransfer> = .uploadTotal()
    ) {
        self.uploadsPaused = uploadsPaused
        self.fileShares = fileShares
        self.releaseProgress = releaseProgress
        self.filesBeingSent = filesBeingSent
    }

    public func applyUploadsPaused(_ paused: Bool) {
        uploadsPaused = paused
    }

    /// The files being sent together, while any is, which the stream hands
    /// the native views.
    public nonisolated var totalProgress: LatestSource<BridgeUploadTransfer> {
        filesBeingSent.only
    }

    /// The transfer of a release with files being sent, which the stream
    /// hands the native views.
    public nonisolated func uploadProgress(forRelease releaseId: String)
        -> LatestSource<BridgeReleaseUploadTransfer>
    {
        releaseProgress.source(for: releaseId)
    }

    /// The share a file being sent has moved, which the stream hands the
    /// native view.
    public nonisolated func fileShare(forFile fileId: String)
        -> LatestSource<Double>
    {
        fileShares.source(for: fileId)
    }
}
