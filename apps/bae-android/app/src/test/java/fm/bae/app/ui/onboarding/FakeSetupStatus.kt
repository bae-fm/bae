package fm.bae.app.ui.onboarding

import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.fakecore.FakeLibrarySetup
import fm.bae.fastvalues.LatestStream
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.channels.Channel
import uniffi.bae_bridge_shared.BridgeBootstrapState

/** Where a fake host's restore or join stands: nothing, since a fake says no state. */
internal fun fakeSetupStatus(): LibrarySetupStatus =
    LibrarySetupStatus.written(
        FakeLibrarySetup(),
        pulled({ awaitCancellation() }, {}),
        LatestStream.written(),
        CoroutineScope(Dispatchers.Unconfined),
    )

/** States a test says in place of core: each [say] answers the next pull. */
internal class SaidStates : PulledSubscription<BridgeBootstrapState> {
    private val said = Channel<BridgeBootstrapState>(Channel.UNLIMITED)

    fun say(state: BridgeBootstrapState) {
        said.trySend(state)
    }

    override suspend fun next(): BridgeBootstrapState = said.receive()

    override suspend fun cancel() {
        said.close()
    }
}
