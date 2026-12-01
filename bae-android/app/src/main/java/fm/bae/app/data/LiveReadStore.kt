package fm.bae.app.data

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.CoroutineScope

private val logger = BaeLogger("bae.LiveReadStore")

/**
 * One live read a screen opens for a [Parameter] and closes when it leaves: [state] is its latest answer, and a
 * failure replaces the value until the next value arrives.
 */
internal class LiveReadStore<Parameter, Value>(
    private val scope: CoroutineScope,
    private val open: (Parameter) -> PulledSubscription<Value>,
) {
    var state by mutableStateOf<LiveQueryState<Value>>(LiveQueryState.Waiting)
        private set
    private var parameter: Parameter? = null
    private var deliveries: ScreenSubscription<Value>? = null

    fun activate(value: Parameter) {
        if (deliveries != null && parameter == value) return
        deactivate()
        parameter = value
        deliveries =
            ScreenSubscription(
                open(value),
                scope,
                onValue = { state = LiveQueryState.Answered(it) },
                onError = {
                    logger.error("live read failed", it)
                    state = LiveQueryState.Failed(it)
                },
            )
    }

    fun deactivate() {
        deliveries?.stop()
        deliveries = null
        parameter = null
        state = LiveQueryState.Waiting
    }
}
