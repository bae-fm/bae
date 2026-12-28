package fm.bae.app.data

import androidx.compose.runtime.mutableStateOf
import fm.bae.fastvalues.LatestFeed
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.feed
import fm.bae.fastvalues.only
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_shared.BridgeException

/** A running deletion of the data a reset left: the [size] it was confirmed for, in bytes, and the [share] deleted. */
data class RunningDeletion(
    val size: ULong,
    val share: LatestSource<Double>,
)

/**
 * The deletion of the data a reset left, which runs on as screens come and go, so the open library holds that it runs.
 */
class BeforeResetDeletion(
    private val settings: BridgeSettingsInterface,
    private val messages: SessionMessages,
) {
    private val size = mutableStateOf<ULong?>(null)
    private val shares = LatestStream.beforeResetDeletion()

    /** The deletion that runs; null while none does. */
    val running: RunningDeletion? get() = size.value?.let { RunningDeletion(it, shares.only) }

    /** Follow how far a running deletion has got, until the returned feed is cancelled. */
    fun feed(
        scope: CoroutineScope,
        reportBug: (BridgeException) -> Unit,
    ): LatestFeed = shares.feed(settings, scope, reportBug)

    /** Delete the data, which takes [bytes] on this phone. [running] says it runs until core answers. */
    fun delete(bytes: ULong) {
        messages.perform("delete data from before the reset") {
            size.value = bytes
            try {
                settings.deleteDataFromBeforeReset()
            } finally {
                size.value = null
            }
        }
    }
}
