package fm.bae.app.ui

import uniffi.bae_bridge.BridgeDownloadQueueActivity
import uniffi.bae_bridge.BridgeException
import uniffi.bae_bridge.BridgeSyncIndicator
import uniffi.bae_bridge.BridgeUploadQueueActivity

/** What a preview of the Activity button and sheet shows, as the store's reads hold it. */
data class PreviewActivity(
    val moving: Boolean,
    val held: Boolean,
    val failure: BridgeException?,
    val syncing: Boolean,
    val uploads: BridgeUploadQueueActivity?,
    val pins: BridgeDownloadQueueActivity?,
) {
    val indicator: BridgeSyncIndicator get() = BridgeSyncIndicator(moving = moving, held = held, failure = failure)
}
