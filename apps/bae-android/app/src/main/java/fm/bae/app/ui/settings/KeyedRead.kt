package fm.bae.app.ui.settings

import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import fm.bae.app.BaeLogger
import fm.bae.app.data.Shown
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import uniffi.bae_bridge_shared.BridgeException

private val logger = BaeLogger("bae.KeyedRead")

/**
 * One live read that a screen asks for by a key, such as a member id or a place, while the screen shows it. Asking
 * for another key replaces the read, and [shown] keeps the last value until the new read returns its first, so the
 * screen compares the key when it must not draw another key's value. [subscribe] starts the read of a key, and may
 * suspend while the core opens it; a read that can't start or that fails goes to [onError], and [what] names the
 * read in the log. [onValue] runs when the
 * current read delivers a value.
 */
class KeyedRead<Key, Value>(
    private val scope: CoroutineScope,
    private val what: String,
    private val subscribe: suspend (Key) -> PulledSubscription<Value>,
    private val onError: (BridgeException) -> Unit,
    private val onValue: () -> Unit = {},
    /** Where [shown] is, which a screen keeps to show again after another covered it. */
    private val kept: MutableState<Shown<Key, Value>?> = mutableStateOf(null),
) {
    /**
     * The value the read returned last, with the key it asked for; null before the first read returns, and after
     * [hide] or [forget].
     */
    val shown: Shown<Key, Value>? get() = kept.value

    /** The key the running read asks for, while one runs. */
    private var key: Key? = null
    private var subscription: ScreenSubscription<Value>? = null

    /** The start of the running read, until it has opened its subscription. */
    private var opening: Job? = null

    /** Which read a callback belongs to; one from a replaced read is dropped. */
    private var generation = 0

    /** Read [key], replacing the read of another key. Asking again for the key that runs changes nothing. */
    fun show(key: Key) {
        if ((subscription != null || opening != null) && this.key == key) return
        stop()
        this.key = key
        val generation = generation
        opening =
            scope.launch {
                val read =
                    try {
                        subscribe(key)
                    } catch (e: BridgeException) {
                        logger.error("reading $what failed", e)
                        if (generation == this@KeyedRead.generation) onError(e)
                        return@launch
                    }
                if (generation != this@KeyedRead.generation) {
                    read.cancel()
                    return@launch
                }
                opening = null
                subscription = subscribed(read, key, generation)
            }
    }

    private fun subscribed(
        read: PulledSubscription<Value>,
        key: Key,
        generation: Int,
    ) = ScreenSubscription(
        read,
        scope,
        onValue = { value ->
            if (generation == this.generation) {
                kept.value = Shown(key, value)
                onValue()
            }
        },
        onError = { error ->
            logger.error("reading $what failed", error)
            if (generation == this.generation) onError(error)
        },
    )

    /** End the read and forget what it returned, once no screen shows it. */
    fun hide() {
        stopReading()
        forget()
    }

    /** End the read and keep what it returned, which shows until the next read returns. */
    fun stopReading() {
        stop()
        key = null
    }

    /** Forget what the read returned, as when it failed. */
    fun forget() {
        kept.value = null
    }

    private fun stop() {
        generation++
        opening?.cancel()
        opening = null
        subscription?.stop()
        subscription = null
    }
}
