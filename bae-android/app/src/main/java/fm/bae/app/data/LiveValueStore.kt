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
 * until the read answers again.
 */
internal class LiveValueStore<Value>(
    private val open: () -> PulledSubscription<Value>,
    private val scope: CoroutineScope,
) {
    /** The read's latest answer; waiting while the read is not open. */
    var read by mutableStateOf<LiveQueryState<Value>>(LiveQueryState.Waiting)
        private set

    /** The value the read last delivered; null until the first and after a failure. */
    val value: Value? get() = read.answer

    private var deliveries: ScreenSubscription<Value>? = null

    fun activate() {
        if (deliveries != null) return
        read = LiveQueryState.Waiting
        deliveries =
            ScreenSubscription(
                open(),
                scope,
                onValue = { value -> read = LiveQueryState.Answered(value) },
                onError = { error ->
                    logger.error("a live value read failed", error)
                    read = LiveQueryState.Failed(error)
                },
            )
    }

    fun deactivate() {
        deliveries?.stop()
        deliveries = null
        read = LiveQueryState.Waiting
    }

    fun retry() {
        deactivate()
        activate()
    }
}
