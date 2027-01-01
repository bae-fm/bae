package fm.bae.app

import android.os.Looper
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncLine
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeFastValueStream
import fm.bae.fastvalues.streamKey
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeActivityBar
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge.BridgeFastValue
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_sync.BridgeActivityRing
import uniffi.bae_bridge_sync.BridgeSyncIndicator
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

        handle.syncStatus.deliver(BridgeFixtures.syncStatus("core.sync.syncing", BridgeSyncTone.NEUTRAL))
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("core.sync.syncing", (store.line.value as SyncLine.Read).shown.status.key)

        handle.syncStatus.deliver(BridgeFixtures.syncStatus("core.sync.synced", BridgeSyncTone.SUCCESS))
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("core.sync.synced", (store.line.value as SyncLine.Read).shown.status.key)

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

        val moving =
            BridgeSyncIndicator(ring = BridgeActivityRing.Turns, held = false, metadataWaiting = false, failure = null, fullDisk = null)
        handle.syncIndicator.deliver(moving)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(moving, store.indicator.value)

        val uploading =
            BridgeUploadQueueActivity(BridgeTransferBatch(done = 0u, total = 2u), wait = null, paused = false)
        handle.uploadingLine.deliver(uploading)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(uploading, store.uploads.value)

        handle.uploadingLine.deliver(null)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(null, store.uploads.value)

        session.disposeOnMain(scope)
        scope.cancel()
    }

    @Test
    fun aFailedBarStaysTheStoresErrorUntilItsLineIsReadAgain() {
        val bars = FakeFastValueStream()
        val handle =
            object : FakeAppHandle() {
                override fun feedActivityBars(): FastValueStream = bars

                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val store = SyncActivityStore()
        val session = openTestLibrary(handle, syncActivity = store)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        session.wireUp(scope, testStartSubscriptions(handle))
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")
        val failed = BridgeActivityBar.Failed(failure)
        val share = BridgeActivityBar.Share(0.5)

        fun pull(
            line: BridgeActivityLine,
            bar: BridgeActivityBar,
        ) {
            bars.deliver(line.streamKey, BridgeFastValue.ActivityBar(bar))
            shadowOf(Looper.getMainLooper()).idle()
        }

        pull(BridgeActivityLine.MOVING_TO_THIS_DEVICE, failed)
        assertEquals("a phone has no Moving to this device line", null, store.error.value)

        pull(BridgeActivityLine.PINS, failed)
        assertEquals(NoErrorDisplays.display(failure), store.error.value)

        pull(BridgeActivityLine.UPLOADS, share)
        assertEquals("the pins bar is still not read", NoErrorDisplays.display(failure), store.error.value)

        pull(BridgeActivityLine.PINS, share)
        assertEquals(null, store.error.value)

        pull(BridgeActivityLine.SYNCING_CHANGES, failed)
        assertEquals(true, store.syncingBarFailed.value)
        assertEquals(NoErrorDisplays.display(failure), store.error.value)

        // A bar with nothing to count is read all the same.
        pull(BridgeActivityLine.SYNCING_CHANGES, BridgeActivityBar.Uncounted)
        assertEquals(false, store.syncingBarFailed.value)
        assertEquals(null, store.error.value)

        session.disposeOnMain(scope)
        scope.cancel()
    }
}
