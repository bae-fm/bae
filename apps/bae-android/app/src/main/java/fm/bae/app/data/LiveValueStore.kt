package fm.bae.app.data

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.CoroutineScope

private val logger = BaeLogger("bae.LiveValueStore")

/**
 * One live read of a single value, open while a view needs it: [activate] opens it, [deactivate] ends
 * it and keeps its answer for the next view, and [retry] opens another after a failure. A failure replaces the value
 * until the read answers again. Views that are on screen together share the read: it opens with the
 * first [activate] and ends with the last [deactivate].
 */
class LiveValueStore<Value>(
    private val openRead: () -> PulledSubscription<Value>,
    private val scope: CoroutineScope,
) {
    /** The latest answer of the read, or of the one before it; waiting until a read has answered. */
    var read by mutableStateOf<LiveQueryState<Value>>(LiveQueryState.Waiting)
        private set

    /** The value the read last delivered; null until the first and after a failure. */
    val value: Value? get() = read.answer

    private var deliveries: ScreenSubscription<Value>? = null
    private var users = 0

    fun activate() {
        users++
        if (deliveries != null) return
        open()
    }

    fun deactivate() {
        if (users > 0) users--
        if (users == 0) stop()
    }

    private fun open() {
        deliveries =
            ScreenSubscription(
                openRead(),
                scope,
                onValue = { value -> read = LiveQueryState.Answered(value) },
                onError = { error ->
                    logger.error("a live value read failed", error)
                    read = LiveQueryState.Failed(error)
                },
            )
    }

    /** End the read for every view, as when the library closes. */
    fun end() {
        users = 0
        close()
    }

    private fun stop() {
        deliveries?.stop()
        deliveries = null
    }

    private fun close() {
        stop()
        read = LiveQueryState.Waiting
    }

    fun retry() {
        close()
        open()
    }
}
