package fm.bae.screensubscription

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.bae_bridge_shared.BridgeException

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
 *
 * Core refuses a cancel with [BridgeException.ShuttingDown] once the runtime is ending with the process. The read
 * ends with the runtime then, so that cancel succeeds.
 */
fun <Value> pulled(
    pullNext: suspend () -> Value,
    cancelPulls: suspend () -> Unit,
): PulledSubscription<Value> =
    object : PulledSubscription<Value> {
        override suspend fun next(): Value = pullNext()

        override suspend fun cancel() {
            try {
                cancelPulls()
            } catch (_: BridgeException.ShuttingDown) {
                return
            }
        }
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
 * the screen there, until [stop], until [scope] ends or until the subscription ends. However its pulls end, by one
 * of those or by a handler that throws, it cancels its source, once, and so it does on a scope that had already
 * ended. A subscription that owes its first value counts that wait until a value, failure, or end. [ofChanges]
 * counts no wait. With [answering], the caller marks when a request starts and which value or failure answers it.
 */
class ScreenSubscription<Value> private constructor(
    private val source: PulledSubscription<Value>,
    private val scope: CoroutineScope,
    onValue: (Value) -> Unit,
    onError: (BridgeException) -> Unit,
    private val answers: Answers,
) {
    /** What a subscription's values answer. */
    private sealed interface Answers {
        /** Nothing: the source answers only when its value changes. */
        data object Changes : Answers

        /** The subscription's own wait for its first value, which that value or failure answers. */
        class FirstValue(
            val wait: ReadAnswerWait,
        ) : Answers

        /** What the caller asks through [wait], which the caller answers. */
        class Requests(
            val wait: ReadAnswerWait,
        ) : Answers
    }

    /** Read [source], which owes its first value: core answers its first pull at once. */
    constructor(
        source: PulledSubscription<Value>,
        scope: CoroutineScope,
        onValue: (Value) -> Unit,
        onError: (BridgeException) -> Unit,
    ) : this(
        source,
        scope,
        onValue,
        onError,
        Answers.FirstValue(ReadAnswerWait(scope.coroutineContext[UnansweredReads]).apply { ask() }),
    )

    private var stopped = false

    private val pulls: Job =
        scope
            .launch(Dispatchers.Main.immediate) {
                source.pullEach(
                    onValue = { value ->
                        answered()
                        onValue(value)
                    },
                    onError = { error ->
                        answered()
                        onError(error)
                    },
                )
            }
            // The job's end covers each way the pulls stop, a closed scope that never started them included.
            .also { job -> job.invokeOnCompletion { ended() } }

    private fun answered() {
        (answers as? Answers.FirstValue)?.wait?.answer()
    }

    private fun ended() {
        // Ends even when the session's scope is closing.
        scope.launch(NonCancellable) { source.cancel() }
        when (answers) {
            Answers.Changes -> {}

            is Answers.FirstValue -> {
                answers.wait.answer()
            }

            // A caller that stops the subscription has answered its wait, or asks on it again.
            is Answers.Requests -> {
                if (!stopped) answers.wait.answer()
            }
        }
    }

    companion object {
        /**
         * Read [source], which answers only when its value changes, so it owes no value now: the
         * rest of a [StartedSubscription], whose first value the caller took.
         */
        fun <Value> ofChanges(
            source: PulledSubscription<Value>,
            scope: CoroutineScope,
            onValue: (Value) -> Unit,
            onError: (BridgeException) -> Unit,
        ): ScreenSubscription<Value> = ScreenSubscription(source, scope, onValue, onError, Answers.Changes)

        /**
         * Read [source], whose values answer what the caller asks of it through [wait]: the caller asks the wait
         * with each request, and answers it with the value or failure that answers the request.
         */
        fun <Value> answering(
            source: PulledSubscription<Value>,
            scope: CoroutineScope,
            wait: ReadAnswerWait,
            onValue: (Value) -> Unit,
            onError: (BridgeException) -> Unit,
        ): ScreenSubscription<Value> = ScreenSubscription(source, scope, onValue, onError, Answers.Requests(wait))
    }

    /** Stop pulling and end the subscription. */
    fun stop() {
        stopped = true
        pulls.cancel()
    }
}
