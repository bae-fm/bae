package fm.bae.app.ui.activity

import android.content.Context
import fm.bae.app.DisplayError
import fm.bae.app.displayError
import fm.bae.app.metadataWaitText
import fm.bae.app.queueWaitText
import fm.bae.app.uploadQueueWaitText
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity

/**
 * The words that core's catalog and error lines make for the activity's reads: sync's failure as the
 * person reads it (nothing for a cancellation), the full disk that stopped a write, what holds each
 * queue back and what the downloads of metadata wait for. They resolve through the bridge, so the list
 * is handed them rather than making them.
 */
data class ActivityWords(
    val failure: DisplayError?,
    val fullDisk: DisplayError?,
    val uploadsWait: String?,
    val pinsWait: String?,
    val metadataWait: String?,
)

internal fun activityWords(
    context: Context,
    indicator: BridgeSyncIndicator?,
    uploads: BridgeUploadQueueActivity?,
    pins: BridgeDownloadQueueActivity?,
    metadata: BridgeMetadataActivity?,
) = ActivityWords(
    failure = indicator?.failure?.let { context.displayError(it) },
    fullDisk = indicator?.fullDisk?.let { context.displayError(it) },
    uploadsWait = uploads?.wait?.let { context.uploadQueueWaitText(it) },
    pinsWait = pins?.wait?.let { context.queueWaitText(it) },
    metadataWait = metadata?.wait?.let { context.metadataWaitText(it) },
)
