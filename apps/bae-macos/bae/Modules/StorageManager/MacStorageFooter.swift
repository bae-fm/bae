import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Foundation
import MacServices
import SwiftUI

/// Footer under the storage table: the current filter's release count and
/// total size on the left; on the right, each transfer queue holding work,
/// with how fast it goes and the control that pauses or resumes it whole.
struct MacStorageFooter: View {
    @CountsBody(MacStorageFooter.self)
    private var countsBody

    /// The list whose count gives the release count and the total size of
    /// every row the current filter matches, neither shown until the count
    /// answers.
    let list: StorageList
    /// Each transfer queue holding work; nil, and not shown, while it holds
    /// none and until its read answers.
    let uploadQueue: BridgeUploadQueueRun?
    let downloadQueue: BridgeReleaseQueueRun?
    let outputQueue: BridgeReleaseQueueRun?

    /// The count and total as one text, as the board draws the count with the
    /// dot and the total. No releases, no total: the preview's empty footer
    /// counts only.
    private var summary: Text? {
        // An Int, so the text reads the catalog's "%lld releases".
        let releases = list.count.map { Text("\(Int($0.rows)) releases") }
        let total = list.totalSize.flatMap {
            $0 > 0 ? Text("Total: \($0.fileSizeText)") : nil
        }
        return switch (releases, total) {
        case (let releases?, let total?):
            releases + Text(verbatim: FactList.separator) + total
        case (let releases?, nil): releases
        case (nil, let total?): Text(verbatim: FactList.glyph + " ") + total
        case (nil, nil): nil
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            MacDivider()
            HStack(spacing: ThemeSpace.group) {
                if let summary {
                    summary
                }
                Spacer()
                if let uploads = uploadQueue {
                    MacTransferQueueRate(
                        queue: .uploads,
                        paused: uploads.wait == .paused(by: .person),
                        hold: uploads.wait?.text
                    ) {
                        StorageUploadRate()
                    }
                }
                if let downloads = downloadQueue {
                    MacTransferQueueRate(
                        queue: .downloads,
                        paused: downloads.wait == .paused,
                        hold: downloads.wait?.text
                    ) {
                        if let active = downloads.active {
                            StoragePinRate(releaseId: active)
                        }
                    }
                }
                if let outputs = outputQueue {
                    MacTransferQueueRate(
                        queue: .outputs,
                        paused: outputs.wait == .paused,
                        hold: outputs.wait?.text
                    ) {
                        if let active = outputs.active {
                            StorageOutputPercent(releaseId: active)
                        }
                    }
                }
            }
            .lineLimit(1)
            .foregroundStyle(Theme.textSecondary)
            .themeText(.body)
            .padding(.horizontal)
            .padding(.vertical, ThemeSpace.related)
        }
        .countsLayout(countsBody)
    }
}

/// `MacStorageFooter` over what the Storage Manager's store reads: each
/// queue's value. Only this view reads them, so a change to one redraws the
/// footer and not the window around it.
struct MacStorageFooterContainer: View {
    @CountsBody(MacStorageFooterContainer.self)
    private var countsBody

    let list: StorageList
    let store: StorageManagerStore

    var body: some View {
        MacStorageFooter(
            list: list,
            uploadQueue: store.uploadQueue,
            downloadQueue: store.downloadQueue,
            outputQueue: store.outputQueue
        )
        .countsLayout(countsBody)
    }
}

/// How fast every file being sent goes together, which the stream hands a
/// native label with each new total. A zero reading shows nothing.
private struct StorageUploadRate: View {
    @CountsBody(StorageUploadRate.self)
    private var countsBody

    @Environment(OutboxStore.self)
    private var outboxStore

    var body: some View {
        StreamLabel(stream: .uploadRate(outboxStore.totalProgress))
            .countsLayout(countsBody)
    }
}

/// How fast the pin queue's running release has downloaded, which the stream
/// hands a native label with each new progress of the release.
private struct StoragePinRate: View {
    @CountsBody(StoragePinRate.self)
    private var countsBody

    let releaseId: String
    @Environment(DownloadStore.self)
    private var downloadStore

    var body: some View {
        StreamLabel(
            stream: .pinRate(
                downloadStore.downloadProgress(forRelease: releaseId)
            )
        )
        .countsLayout(countsBody)
    }
}

/// How far the output queue's running release has been written, which the
/// stream hands a native label with each new percent of the release.
private struct StorageOutputPercent: View {
    @CountsBody(StorageOutputPercent.self)
    private var countsBody

    let releaseId: String
    @Environment(OutputStore.self)
    private var outputStore

    var body: some View {
        StreamLabel(
            stream: .exportPercent(
                outputStore.exportProgress(forRelease: releaseId)
            )
        )
        .countsLayout(countsBody)
    }
}
