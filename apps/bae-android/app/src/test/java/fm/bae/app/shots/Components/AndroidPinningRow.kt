package fm.bae.app.shots

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.ui.storage.AndroidPinningRow
import org.junit.Test
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgeDownloadState

/** The component shots of `AndroidPinningRow`, one for each row of its preview. */
class AndroidPinningRowShots : BaeBoardShot() {
    @Test
    fun androidComponentPinningRowQueued() =
        component("android.component.pinning-row.queued") {
            PinningRow(previewDownload("rel-1", "Winter Kitchen", 10UL, 331_000_000UL, BridgeDownloadState.Queued))
        }

    @Test
    fun androidComponentPinningRowPinning() =
        component("android.component.pinning-row.pinning") {
            PinningRow(previewDownload("rel-2", "Late Arrivals", 10UL, 344_000_000UL, BridgeDownloadState.Active))
        }

    @Test
    fun androidComponentPinningRowFailed() =
        component("android.component.pinning-row.failed") {
            PinningRow(
                previewDownload("rel-3", "Glass Harbor", 9UL, 356_000_000UL, BridgeDownloadState.Failed(networkUnreachable)),
            )
        }

    @Test
    fun androidComponentPinningRowWaitingOriginalMissing() =
        component("android.component.pinning-row.waiting-original-missing") {
            PinningRow(
                previewDownload(
                    "rel-3",
                    "Glass Harbor",
                    9UL,
                    356_000_000UL,
                    BridgeDownloadState.Waiting(KeptLibrary.missingOriginal),
                ),
            )
        }

    @Test
    fun androidComponentPinningRowReleaseRemoved() =
        component("android.component.pinning-row.release-removed") {
            PinningRow(previewDownload("rel-4", null, 9UL, 356_000_000UL, BridgeDownloadState.Queued))
        }
}

private fun previewDownload(
    releaseId: String,
    title: String?,
    files: ULong,
    bytes: ULong,
    state: BridgeDownloadState,
) = PreviewData.downloadOp(releaseId = releaseId, state = state, title = title, fileCount = files, totalSize = bytes)

/** The row with the divider the Pinning screen draws after each row, which the board's row carries as its bottom border. */
@Composable
private fun PinningRow(op: BridgeDownloadOp) {
    Column {
        AndroidPinningRow(
            op,
            PreviewData
                .downloadStore(
                    downloadingReleaseId = op.releaseId,
                    transfer = PreviewData.downloadTransferProgress(bytesDone = 120_000_000UL, bytesTotal = 344_000_000UL, fraction = 0.35),
                ).latestProgress(op.releaseId),
            onCancel = {},
            onRetry = {},
        )
        AndroidDivider()
    }
}
