package fm.bae.app.data

import fm.bae.app.DisplayError
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.streamKey
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity

/**
 * What sync is doing on this device, as core reports it: the top bar's Activity button and the sheet it
 * opens read it here. Each read has its own live query in core and its own value here: the indicator,
 * whether a pass moves, each transfer line and the Downloading metadata line. A phone makes nothing local, so it
 * has no Moving to this device line.
 */
class SyncActivityStore(
    /**
     * Each line's bar: the share of its work done, which core's stream fills, none for Syncing changes while
     * nothing counts it.
     */
    val bars: LatestStream<Double> = LatestStream.activityBars(),
) {
    /** The reads that can fail, each until it is read again. */
    enum class Read { INDICATOR, SYNCING, UPLOADS, PINS, METADATA, UPLOADS_BAR, PINS_BAR, SYNCING_BAR }

    private val mutableIndicator = MutableStateFlow<BridgeSyncIndicator?>(null)

    /**
     * What the indicator shows: sync's failure, its ring, whether it shows the pause symbol and whether metadata
     * only waits.
     */
    val indicator: StateFlow<BridgeSyncIndicator?> = mutableIndicator.asStateFlow()

    private val mutableSyncing = MutableStateFlow(false)

    /**
     * Whether the sheet's Syncing changes line shows: coven's sync state is syncing, or bae sends a picture.
     */
    val syncing: StateFlow<Boolean> = mutableSyncing.asStateFlow()

    private val mutableUploads = MutableStateFlow<BridgeUploadQueueActivity?>(null)

    /** The Uploading line, while its batch holds a release. */
    val uploads: StateFlow<BridgeUploadQueueActivity?> = mutableUploads.asStateFlow()

    private val mutablePins = MutableStateFlow<BridgeDownloadQueueActivity?>(null)

    /** The Pinning line, while its batch holds a release. */
    val pins: StateFlow<BridgeDownloadQueueActivity?> = mutablePins.asStateFlow()

    private val mutableMetadata = MutableStateFlow<BridgeMetadataActivity?>(null)

    /** The Downloading metadata line, while anyone is left to download. */
    val metadata: StateFlow<BridgeMetadataActivity?> = mutableMetadata.asStateFlow()

    private val mutableSyncingBarFailed = MutableStateFlow(false)

    /** Whether the Syncing changes line's bar failed to read, until it is read again: the line draws no bar. */
    val syncingBarFailed: StateFlow<Boolean> = mutableSyncingBarFailed.asStateFlow()

    private val failures = mutableMapOf<Read, DisplayError>()
    private val mutableError = MutableStateFlow<DisplayError?>(null)

    /** Why a read couldn't be read, until it is read again. */
    val error: StateFlow<DisplayError?> = mutableError.asStateFlow()

    fun applyIndicator(value: BridgeSyncIndicator) {
        mutableIndicator.value = value
        read(Read.INDICATOR)
    }

    fun applySyncing(value: Boolean) {
        mutableSyncing.value = value
        read(Read.SYNCING)
    }

    fun applyUploads(value: BridgeUploadQueueActivity?) {
        mutableUploads.value = value
        read(Read.UPLOADS)
    }

    fun applyPins(value: BridgeDownloadQueueActivity?) {
        mutablePins.value = value
        read(Read.PINS)
    }

    fun applyMetadata(value: BridgeMetadataActivity?) {
        mutableMetadata.value = value
        read(Read.METADATA)
    }

    fun fail(
        read: Read,
        error: DisplayError,
    ) = synchronized(failures) {
        failures[read] = error
        publishFailures()
    }

    /** [read] was read again, so [error] no longer says why it couldn't be. */
    fun read(read: Read) =
        synchronized(failures) {
            failures.remove(read)
            publishFailures()
        }

    private fun publishFailures() {
        mutableError.value = Read.entries.firstNotNullOfOrNull { failures[it] }
        mutableSyncingBarFailed.value = Read.SYNCING_BAR in failures
    }

    /** The bar of [line], for the View that draws it. */
    fun bar(line: BridgeActivityLine): LatestSource<Double> = bars.source(line.streamKey)
}
