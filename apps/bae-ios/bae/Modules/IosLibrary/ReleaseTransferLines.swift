import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// What of a release moves between this iPhone and the cloud, under the
/// album page's header: the upload line while the release waits in the
/// upload queue, then the pin control while a pin waits, runs or has
/// failed. A release that is not pinned, or is pinned, shows no pin control:
/// the album's menu offers Pin or Unpin for it.
struct ReleaseTransferLines: View {
    @CountsBody(ReleaseTransferLines.self)
    private var countsBody

    let releaseId: String
    let storage: BridgeReleaseStorageBand

    @Environment(DownloadStore.self)
    private var downloadStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if case .uploading(let step) = storage.change {
                IosUploadLine(
                    phase: step.phaseText,
                    missing: missingFile(of: step)
                )
            }
            if let pin = pinState {
                IosPinControl(pin, onCancel: cancel)
            }
        }
        .countsLayout(countsBody)
    }

    /// The file whose missing original the upload waits for, when it does.
    private func missingFile(of step: BridgeUploadStep) -> String? {
        switch step {
        case .waitingForFile(let fileName): fileName
        case .sending, .queued: nil
        }
    }

    private var pinState: IosPinState? {
        switch storage.downloadStatus {
        case .queued:
            .queued
        case .downloading:
            .downloading(progress: downloadStore.downloadProgress(forRelease: releaseId))
        case .waiting(let original):
            .waiting(line: original.localizedLine, retry: retry)
        case .failed(let error):
            .failed(
                details: { messages.show(error) },
                retry: retry
            )
        case .available, .downloaded, nil:
            nil
        }
    }

    private func cancel() {
        let downloads = downloads
        let releaseId = releaseId
        messages.perform("cancel the download of \(releaseId)") {
            try await downloads.cancelDownload(releaseId)
        }
    }

    private func retry() {
        let downloads = downloads
        let releaseId = releaseId
        messages.perform("retry the download of \(releaseId)") {
            try await downloads.retryDownload(releaseId)
        }
    }
}
