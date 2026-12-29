package fm.bae.app.core

import android.app.Application
import androidx.compose.ui.test.junit4.v2.createComposeRule
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.activity.ringShare
import fm.bae.app.ui.components.AndroidProgressRing
import fm.bae.app.ui.components.RingShare
import fm.bae.app.ui.ring
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.streamKey
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge_sync.BridgeActivityRing
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeRingLine
import uniffi.bae_bridge_sync.BridgeTransferBatch

/** What the Activity button's ring shows for core's ring. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class ActivityRingShareTest {
    @get:Rule
    val compose = createComposeRule()

    private val bars = LatestStream.activityBars(BridgeActivityLine.entries.associateWith { 0.5 })
    private val store = SyncActivityStore(bars)

    private fun share(
        line: BridgeRingLine,
        metadata: BridgeMetadataActivity? = null,
    ): RingShare = ringShare(BridgeActivityRing.Fills(line), store::bar, metadata)

    @Test
    fun theRingShowsTheShareOfTheLineItFillsBy() {
        for ((line, bar) in listOf(
            BridgeRingLine.UPLOADING to BridgeActivityLine.UPLOADS,
            BridgeRingLine.PINNING to BridgeActivityLine.PINS,
            BridgeRingLine.MOVING_TO_THIS_DEVICE to BridgeActivityLine.MOVING_TO_THIS_DEVICE,
            BridgeRingLine.SYNCING_CHANGES to BridgeActivityLine.SYNCING_CHANGES,
        )) {
            assertEquals(RingShare.Followed(store.bar(bar), turnsWithoutShare = true), share(line))
        }

        val metadata = BridgeMetadataActivity(BridgeTransferBatch(done = 3u, total = 12u), share = 0.25, wait = null)
        assertEquals(RingShare.Fixed(0.25), share(BridgeRingLine.DOWNLOADING_METADATA, metadata))
        assertEquals(RingShare.Turning, share(BridgeRingLine.DOWNLOADING_METADATA))
        assertEquals(RingShare.Turning, ringShare(BridgeActivityRing.Turns, store::bar, metadata))
    }

    /** A failed read leaves the line's key with no value. */
    @Test
    fun theArcTurnsOnceTheLinesBarHasNoShare() {
        compose.setContent { TestTheme { AndroidProgressRing(share(BridgeRingLine.PINNING)) } }
        val ring = checkNotNull(compose.ring())
        assertFalse(ring.isTurning)

        bars.write(BridgeActivityLine.PINS.streamKey, null)
        assertTrue(ring.isTurning)
    }
}
