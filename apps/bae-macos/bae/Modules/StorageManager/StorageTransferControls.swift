import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// The selected release's own transfers, as the inspector read them: its
/// download, its export, its upload. Pausing a whole queue is the footer's.
struct StorageTransferControls: View {
    @CountsBody(StorageTransferControls.self)
    private var countsBody

    @Environment(OutputStore.self)
    private var outputStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(Outputs.self)
    private var outputs
    @Environment(Sync.self)
    private var sync
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.clockNow)
    private var clockNow

    let items: [BridgeStorageInspectorTransfer]
    /// The inspector's Restore source file… sheet, which a waiting upload's
    /// row opens.
    @Binding
    var restoring: RestoreFileSheetState?

    var body: some View {
        // Read once, so every row words its queued time against the same
        // moment.
        let now = CurrentMoment.resolve(clockNow)
        VStack(spacing: 0) {
            ForEach(items, id: \.queueId) { item in
                transfer(item, now: now)
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func transfer(
        _ item: BridgeStorageInspectorTransfer,
        now: Date
    ) -> some View {
        switch item {
        case .download(let operation, let summary?):
            MacTransferSummary(
                kind: operation.transferKind,
                counts: summary,
                releaseId: operation.releaseId,
                moving: operation.isRunning
            ) {
                run {
                    try await downloads.cancelDownload(operation.releaseId)
                }
            }
        case .download(let operation, nil):
            failedDownload(operation)
        case .output(let operation):
            // The row's native label alone follows the percent the export
            // reaches.
            VStack(spacing: 0) {
                OutputRow(
                    op: operation,
                    now: now,
                    percent: outputStore.exportProgress(
                        forRelease: operation.releaseId
                    )
                ) {
                    run { try await outputs.cancelOutput(operation.releaseId) }
                }
                MacDivider()
            }
        case .upload(let release, let upload):
            uploadTransfer(release, upload)
        case .moveFailed(let release, let changed, let detail):
            moveFailedTransfer(
                release.id,
                MacFailedTransferRow.Entry.moveFailed(
                    title: release.title,
                    fileCount: release.fileCount,
                    totalSize: release.totalSize,
                    changed: changed,
                    reason: DisplayError(
                        line: String(localized: "Could not move to the cloud"),
                        detail: detail
                    )
                )
            )
        }
    }

    /// A failed download: the row says why and offers its retry and its
    /// cancel.
    private func failedDownload(_ operation: BridgeDownloadOp) -> some View {
        MacFailedTransferRow(
            entry: .download(
                operation,
                onRetry: {
                    run {
                        try await downloads.retryDownload(operation.releaseId)
                    }
                }
            ),
            onCancel: {
                run { try await downloads.cancelDownload(operation.releaseId) }
            }
        )
    }

    /// The release's move to the cloud that failed: the file whose original
    /// changed, with Details and the cancel that ends the move.
    private func moveFailedTransfer(
        _ releaseId: String,
        _ entry: MacFailedTransferRow.Entry
    ) -> some View {
        MacFailedTransferRow(entry: entry) {
            run { try await sync.cancelReleaseTransition(releaseId) }
        }
    }

    /// The release's upload: its counts with Cancel and its bytes while files
    /// move, or, while a missing original holds it, the row that says which
    /// file and offers restoring it.
    @ViewBuilder
    private func uploadTransfer(
        _ release: BridgeInspectedRelease,
        _ upload: BridgeReleaseUpload
    ) -> some View {
        if case .waitingForFile(let missing) = upload.step {
            MacFailedTransferRow(
                entry: .uploadWaiting(
                    title: release.title,
                    fileCount: release.fileCount,
                    totalSize: release.totalSize,
                    missing: missing,
                    onRestore: {
                        restoring = RestoreFileSheetState(
                            releaseId: release.id,
                            missing: missing
                        )
                    }
                )
            ) {
                run { try await sync.cancelReleaseTransition(release.id) }
            }
        }
        else {
            MacTransferSummary(
                kind: .upload,
                counts: upload.summary,
                releaseId: release.id,
                moving: upload.step == .sending
            ) {
                run { try await sync.cancelReleaseTransition(release.id) }
            }
        }
    }

    /// Run a transfer command, surfacing its failure in the Storage Manager
    /// window.
    private func run(_ command: @escaping @Sendable () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            do { try await command() }
            catch { uiStore.showError(error) }
        }
    }
}

extension BridgeDownloadOp {
    fileprivate var transferKind: StorageTransferKind {
        switch kind {
        case .pin: .pin
        case .moveToThisDevice: .moveToThisDevice
        }
    }

    /// Whether the download runs now, rather than waiting its turn or
    /// having failed.
    fileprivate var isRunning: Bool {
        if case .active = state { return true }
        return false
    }
}
