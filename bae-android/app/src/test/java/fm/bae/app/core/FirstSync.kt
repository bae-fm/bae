package fm.bae.app.core

import androidx.compose.ui.test.junit4.ComposeTestRule
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.finishOnMain
import fm.bae.app.session.AppSessionHolder
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/**
 * Waits until a sync pass of [handle]'s library that starts after this call has ended, which a test does before it
 * counts, and after a write, inside what it counts: neither an open nor a write waits for its pass, so the pass's
 * changes could otherwise reach the screen at any time. A retry answers when the first pass after it ends.
 */
internal fun awaitSync(handle: AppHandleInterface) {
    val scope = MainScope()
    val outcome = finishOnMain(scope, "a sync pass") { handle.sync().retryNow() }
    scope.cancel()
    assertEquals(BridgeSyncRetryOutcome.Synced, outcome)
}

/** [awaitSync] of the library the app shows, then until the app shows that nothing syncs and has settled. */
internal fun ComposeTestRule.awaitSync() {
    val session = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }
    awaitSync(session.appHandle)
    val activity = session.syncActivityStore
    waitUntil(HANG_GUARD_MS) {
        waitForIdle()
        activity.indicator.value?.moving == false && !activity.syncing.value
    }
}
