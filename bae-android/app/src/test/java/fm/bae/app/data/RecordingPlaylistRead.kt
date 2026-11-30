package fm.bae.app.data

import fm.bae.screensubscription.PulledSubscription
import kotlinx.coroutines.channels.Channel
import uniffi.bae_bridge.BridgeException
import uniffi.bae_bridge.BridgePlaylistListing

/** A playlists read whose values and failures the test sends, and which records whether its reader cancelled it. */
internal class RecordingPlaylistRead : PulledSubscription<BridgePlaylistListing> {
    private val values = Channel<Result<BridgePlaylistListing>>(Channel.UNLIMITED)
    var cancelled = false
        private set

    override suspend fun next(): BridgePlaylistListing = values.receive().getOrThrow()

    override suspend fun cancel() {
        cancelled = true
    }

    fun emit(listing: BridgePlaylistListing) {
        values.trySend(Result.success(listing))
    }

    fun fail(error: BridgeException) {
        values.trySend(Result.failure(error))
    }
}
