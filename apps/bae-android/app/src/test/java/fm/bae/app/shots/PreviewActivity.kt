package fm.bae.app.shots

import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.activity.TransferLines
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMetadataWait
import uniffi.bae_bridge_sync.BridgeActivityRing
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeRingLine
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeTransferBatch
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity

/** What a shot of the Activity button and sheet shows: the indicator's read and the transfer lines' reads. */
internal data class PreviewActivity(
    val indicator: BridgeSyncIndicator,
    val lines: TransferLines,
)

/** Sync with nothing moving, held or failing. */
internal val idleActivity =
    PreviewActivity(
        indicator = BridgeSyncIndicator(ring = null, held = false, metadataWaiting = false, failure = null, fullDisk = null),
        lines = TransferLines(syncing = false, syncingBarFailed = false, uploads = null, pins = null, metadata = null),
    )

/** A library mid-sync: releases uploading and pinning and, when [needsAttention], sync failing until the person
 *  signs in again. */
internal fun PreviewData.syncActivity(needsAttention: Boolean): PreviewActivity =
    PreviewActivity(
        indicator =
            BridgeSyncIndicator(
                ring = BridgeActivityRing.Fills(BridgeRingLine.UPLOADING),
                held = false,
                metadataWaiting = false,
                failure =
                    if (needsAttention) {
                        BridgeException.Diagnostic(
                            BridgeErrorCategory.SignedOut(BridgeCloudProvider.DROPBOX),
                            "Dropbox answered 401: expired_access_token",
                        )
                    } else {
                        null
                    },
                fullDisk = null,
            ),
        lines =
            TransferLines(
                syncing = true,
                syncingBarFailed = false,
                uploads =
                    BridgeUploadQueueActivity(
                        batch = BridgeTransferBatch(done = 1u, total = 2u),
                        wait = null,
                        paused = false,
                    ),
                pins =
                    BridgeDownloadQueueActivity(
                        batch = BridgeTransferBatch(done = 1u, total = 3u),
                        wait = null,
                        paused = false,
                    ),
                metadata = null,
            ),
    )

internal fun PreviewActivity.withFailure(failure: BridgeException?) = copy(indicator = indicator.copy(failure = failure))

/** The activity with the Downloading metadata line, three of twelve people done, waiting for [wait] when it names one. */
internal fun PreviewActivity.withMetadata(wait: BridgeMetadataWait? = null) =
    copy(
        indicator =
            indicator.copy(
                ring =
                    indicator.ring
                        ?: BridgeActivityRing.Fills(BridgeRingLine.DOWNLOADING_METADATA).takeIf { wait == null },
                metadataWaiting = wait != null,
            ),
        lines = lines.copy(metadata = BridgeMetadataActivity(BridgeTransferBatch(done = 3u, total = 12u), share = 0.25, wait = wait)),
    )

internal fun PreviewActivity.withHeld() = copy(indicator = indicator.copy(held = true))
