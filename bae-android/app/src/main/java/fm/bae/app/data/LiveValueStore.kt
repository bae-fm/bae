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
 * it and forgets its answer, and [retry] opens another after a failure. A failure replaces the value
 * until the read answers again. Views that are on screen together share the read: it opens with the
 * first [activate] and ends with the last [deactivate].
 */
internal class LiveValueStore<Value>(
    private val openRead: () -> PulledSubscription<Value>,
    private val scope: CoroutineScope,
) {
    /** The read's latest answer; waiting while the read is not open. */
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
        if (users == 0) close()
    }

    private fun open() {
        read = LiveQueryState.Waiting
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

    private fun close() {
        deliveries?.stop()
        deliveries = null
        read = LiveQueryState.Waiting
    }

    fun retry() {
        close()
        open()
    }
}
