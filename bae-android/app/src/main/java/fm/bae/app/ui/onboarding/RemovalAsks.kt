package fm.bae.app.ui.onboarding

import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import uniffi.bae_bridge.BridgeLibrary

/** Each library the Libraries screen closed to remove, for the welcome to ask about once. */
internal object RemovalAsks {
    private val closed = Channel<BridgeLibrary>(Channel.CONFLATED)

    val asks: ReceiveChannel<BridgeLibrary> get() = closed

    fun ask(library: BridgeLibrary) {
        closed.trySend(library)
    }
}
