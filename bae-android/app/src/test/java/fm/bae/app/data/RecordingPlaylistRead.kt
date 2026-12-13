package fm.bae.app.data

import fm.bae.screensubscription.PulledSubscription
import kotlinx.coroutines.channels.Channel
import uniffi.bae_bridge_shared.BridgeException

/** A read whose values and failures the test sends, and which records whether its reader cancelled it. */
internal class RecordingPlaylistRead<Value> : PulledSubscription<Value> {
    private val values = Channel<Result<Value>>(Channel.UNLIMITED)
    var cancelled = false
        private set

    override suspend fun next(): Value = values.receive().getOrThrow()

    override suspend fun cancel() {
        cancelled = true
    }

    fun emit(value: Value) {
        values.trySend(Result.success(value))
    }

    fun fail(error: BridgeException) {
        values.trySend(Result.failure(error))
    }
}
