package fm.bae.app.session

import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.data.SyncActivityStore
import fm.bae.fastvalues.LatestFeed
import fm.bae.fastvalues.feed
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge_shared.BridgeException

/**
 * An open library's pulls of what sync is doing into [activity]: the indicator, whether a pass moves, each
 * transfer line, the Downloading metadata line and the transfer lines' bars.
 */
internal class SyncActivityPulls(
    private val appHandle: OpenLibraryHandle,
    private val activity: SyncActivityStore,
    private val bugs: BugReports,
    /** Logs a failed read of a live subscription and words it, or answers null for a cancellation. */
    private val subscriptionFailed: (String, BridgeException) -> DisplayError?,
) {
    /** Subscribe to the indicator and the Activity lines, each a read of its own. */
    fun subscribe(scope: CoroutineScope): List<ScreenSubscription<*>> =
        listOf(
            ScreenSubscription(
                appHandle.syncArea.subscribeSyncIndicator().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyIndicator,
                onError = { error -> failedRead("sync indicator", SyncActivityStore.Read.INDICATOR, error) },
            ),
            ScreenSubscription(
                appHandle.syncArea.subscribeSyncing().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { activity.applySyncing(it.syncing) },
                onError = { error -> failedRead("syncing", SyncActivityStore.Read.SYNCING, error) },
            ),
            ScreenSubscription(
                appHandle.syncArea.subscribeUploadingLine().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyUploads,
                onError = { error -> failedRead("Uploading line", SyncActivityStore.Read.UPLOADS, error) },
            ),
            ScreenSubscription(
                appHandle.syncArea.subscribePinningLine().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyPins,
                onError = { error -> failedRead("Pinning line", SyncActivityStore.Read.PINS, error) },
            ),
            ScreenSubscription(
                appHandle.syncArea.subscribeDownloadingMetadataLine().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyMetadata,
                onError = { error -> failedRead("Downloading metadata line", SyncActivityStore.Read.METADATA, error) },
            ),
        )

    /** Fill the lines' bars from core's stream. */
    fun feedBars(scope: CoroutineScope): LatestFeed =
        activity.bars.feed(
            appHandle,
            scope,
            reportBug = { bugs.report("read the Activity transfer bars", it) },
            onLineRead = ::barRead,
        )

    /**
     * Core read [line]'s bar, or [failure] says why it couldn't: the Activity sheet lists that until core reads
     * the line's bar again.
     */
    private fun barRead(
        line: BridgeActivityLine,
        failure: BridgeException?,
    ) {
        val (name, read) =
            when (line) {
                BridgeActivityLine.UPLOADS -> {
                    "Uploading bar" to SyncActivityStore.Read.UPLOADS_BAR
                }

                BridgeActivityLine.PINS -> {
                    "Pinning bar" to SyncActivityStore.Read.PINS_BAR
                }

                BridgeActivityLine.SYNCING_CHANGES -> {
                    "Syncing changes bar" to SyncActivityStore.Read.SYNCING_BAR
                }

                // A phone has no Moving to this device line, so the sheet lists nothing of it.
                BridgeActivityLine.MOVING_TO_THIS_DEVICE -> {
                    failure?.let { subscriptionFailed("Moving to this device bar", it) }
                    return
                }
            }
        if (failure == null) {
            activity.read(read)
        } else {
            failedRead(name, read, failure)
        }
    }

    /** The read [read] failed: the Activity sheet lists it unless it is a cancellation. */
    private fun failedRead(
        name: String,
        read: SyncActivityStore.Read,
        error: BridgeException,
    ) {
        subscriptionFailed(name, error)?.let { activity.fail(read, it) }
    }
}
