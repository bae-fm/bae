package fm.bae.app

import android.os.Looper
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncLine
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.playback.FakeAppHandle
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncStatusWord
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeSyncStatusSnapshot
import uniffi.bae_bridge_sync.BridgeTransferBatch
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity

/** An open library pulls its sync status and activity into the stores its screens read, each value as it comes. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class SyncPullsTest {
    @Test
    fun eachPulledSyncStatusReachesTheStore() {
        val handle =
            object : FakeAppHandle() {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val store = SyncStatusStore()
        val session = openTestLibrary(handle, store)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        session.wireUp(scope, testStartSubscriptions(handle))
        assertEquals(SyncLine.Checking, store.line.value)

        handle.syncStatus.deliver(status(BridgeSyncStatusWord.SYNCING, "core.sync.syncing", BridgeSyncTone.NEUTRAL))
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(BridgeSyncStatusWord.SYNCING, (store.line.value as SyncLine.Read).shown.status)

        handle.syncStatus.deliver(status(BridgeSyncStatusWord.SYNCED, "core.sync.synced", BridgeSyncTone.SUCCESS))
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(BridgeSyncStatusWord.SYNCED, (store.line.value as SyncLine.Read).shown.status)

        session.disposeOnMain(scope)
        scope.cancel()
    }

    @Test
    fun eachPulledSyncReadReachesItsStore() {
        val handle =
            object : FakeAppHandle() {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val store = SyncActivityStore()
        val session = openTestLibrary(handle, syncActivity = store)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        session.wireUp(scope, testStartSubscriptions(handle))
        assertEquals(null, store.indicator.value)
        assertEquals(null, store.uploads.value)

        val moving = BridgeSyncIndicator(moving = true, held = false, failure = null)
        handle.syncIndicator.deliver(moving)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(moving, store.indicator.value)

        val uploading = BridgeUploadQueueActivity(BridgeTransferBatch(done = 0u, total = 2u), wait = null)
        handle.uploadingLine.deliver(uploading)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(uploading, store.uploads.value)

        handle.uploadingLine.deliver(null)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(null, store.uploads.value)

        session.disposeOnMain(scope)
        scope.cancel()
    }

    private fun status(
        status: BridgeSyncStatusWord,
        statusKey: String,
        tone: BridgeSyncTone,
    ) = BridgeSyncStatusSnapshot(
        shown =
            BridgeSyncShown(
                status = status,
                statusKey = statusKey,
                shortStatusKey = statusKey,
                tone = tone,
                cause = null,
                fix = null,
                lastSynced = null,
            ),
        setupRunning = false,
        hasCloudHome = true,
        undoneSetup = null,
    )
}
