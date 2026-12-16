package fm.bae.app.core

import fm.bae.app.finishOnMain
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/**
 * Waits for the first sync pass that starts after the retry, so the smoke tests copy a synced fixture.
 */
internal fun awaitSync(handle: AppHandleInterface) {
    val scope = MainScope()
    val outcome = finishOnMain(scope, "a sync pass") { handle.sync().retryNow() }
    scope.cancel()
    assertEquals(BridgeSyncRetryOutcome.Synced, outcome)
}
