package fm.bae.screensubscription

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeException

/**
 * A bridge object the app pulls its values from: each [next] answers with the next value core
 * delivers, and [cancel] ends it. Only this module calls [next]; the app reads a subscription
 * through [ScreenSubscription] or [pullEach].
 */
interface PulledSubscription<Value> {
    suspend fun next(): Value

    suspend fun cancel()
}

/**
 * A bridge object's pulls: every object the app pulls from has a `next` and a `cancel`, which
 * uniffi gives no interface in common, so each hands its own, as
 * `subscription.let { pulled(it::next, it::cancel) }`.
 */
fun <Value> pulled(
    pullNext: suspend () -> Value,
    cancelPulls: suspend () -> Unit,
): PulledSubscription<Value> =
    object : PulledSubscription<Value> {
        override suspend fun next(): Value = pullNext()

        override suspend fun cancel() = cancelPulls()
    }

/** These pulls, each value read through [transform]; cancelling the result cancels these. */
fun <Value, Mapped> PulledSubscription<Value>.map(transform: (Value) -> Mapped): PulledSubscription<Mapped> =
    pulled({ transform(next()) }, this::cancel)

/**
 * A subscription whose [first] value is taken, for a store that is made with a value: [rest] pulls
 * the values after it.
 */
class StartedSubscription<Value>(
    val first: Value,
    val rest: PulledSubscription<Value>,
)

/**
 * Wait for the first value of these pulls, which the calling coroutine's [UnansweredReads] counts meanwhile. A first
 * read that fails throws its failure.
 */
suspend fun <Value> PulledSubscription<Value>.start(): StartedSubscription<Value> {
    val first = ReadAnswerWait(currentCoroutineContext()[UnansweredReads])
    first.ask()
    return try {
        StartedSubscription(next(), this)
    } finally {
        first.answer()
    }
}

/**
 * Pull each value and hand it to [onValue] in the calling coroutine, until that coroutine is
 * cancelled or the subscription ends (a pull answers [BridgeException.Cancelled], or
 * [BridgeException.ShuttingDown] once the runtime is ending with the process: neither clears, so
 * pulling on would spin on the answer). A failed read
 * is handed to [onError] and the pulls go on: the next value answers the next read that succeeds.
 */
suspend fun <Value> PulledSubscription<Value>.pullEach(
    onValue: suspend (Value) -> Unit,
    onError: suspend (BridgeException) -> Unit,
) {
    while (currentCoroutineContext().isActive) {
        try {
            onValue(next())
        } catch (_: BridgeException.Cancelled) {
            return
        } catch (_: BridgeException.ShuttingDown) {
            return
        } catch (error: BridgeException) {
            onError(error)
        }
    }
}

/**
 * The one way a screen reads a subscription: [pullEach] on the main thread, handing each value to
 * the screen there, until [stop] or until the subscription ends. The [UnansweredReads] of [scope]
 * counts the subscription until its first value or failure, or until it ends.
 */
class ScreenSubscription<Value>(
    private val source: PulledSubscription<Value>,
    private val scope: CoroutineScope,
    onValue: (Value) -> Unit,
    onError: (BridgeException) -> Unit,
) {
    private val first = ReadAnswerWait(scope.coroutineContext[UnansweredReads]).apply { ask() }
    private val pulls: Job =
        scope
            .launch(Dispatchers.Main.immediate) {
                source.pullEach(
                    onValue = { value ->
                        first.answer()
                        onValue(value)
                    },
                    onError = { error ->
                        first.answer()
                        onError(error)
                    },
                )
            }
            // A job that ends, or that a closed scope never started, leaves no wait behind.
            .also { job -> job.invokeOnCompletion { first.answer() } }

    /** Stop pulling and end the subscription. */
    fun stop() {
        pulls.cancel()
        // Ends even when the session's scope is closing.
        scope.launch(NonCancellable) { source.cancel() }
    }
}
