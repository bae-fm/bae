package fm.bae.fastvalues

import android.app.Activity
import android.os.Looper
import android.view.View
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowChoreographer
import uniffi.bae_bridge.BridgeFastValue
import uniffi.bae_bridge.BridgeTrackBuffered
import uniffi.bae_bridge.BridgeTrackSpan
import uniffi.bae_bridge.KeyedValueStream
import uniffi.bae_bridge.NoHandle
import java.time.Duration

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class FrameFollowingTest {
    /** A stream that holds one track's held parts under every key and counts how often a key is read. */
    private class CountedReads : KeyedValueStream(NoHandle) {
        var reads = 0
        var moving = true

        override suspend fun next(): List<ByteArray> = awaitCancellation()

        override fun latest(key: ByteArray): BridgeFastValue? {
            reads += 1
            return BridgeFastValue.TrackBuffered(held(0.1))
        }

        override fun moving(key: ByteArray): Boolean = moving

        override fun cancel() = Unit
    }

    @Test
    fun aFrameReadsTheKeyOnce() {
        // Frames come one per interval, as a display paces them.
        ShadowChoreographer.setPaused(true)
        ShadowChoreographer.setFrameDelay(FRAME)
        val counted = CountedReads()
        followed(counted)
        val looper = shadowOf(Looper.getMainLooper())
        looper.idleFor(FRAME)
        val before = counted.reads
        looper.idleFor(FRAME)
        looper.idleFor(FRAME)
        looper.idleFor(FRAME)

        assertEquals(3, counted.reads - before)
    }

    @Test
    fun aKeyAtRestIsReadOnceAndNotEachFrame() {
        ShadowChoreographer.setPaused(true)
        ShadowChoreographer.setFrameDelay(FRAME)
        val counted = CountedReads().apply { moving = false }
        followed(counted)
        val looper = shadowOf(Looper.getMainLooper())
        looper.idleFor(FRAME)
        val before = counted.reads

        repeat(3) { looper.idleFor(FRAME) }

        assertEquals(0, counted.reads - before)
    }

    @Test
    fun aPreviewKeyIsShownOnceAndAWriteIsShownWithoutFrames() {
        ShadowChoreographer.setPaused(true)
        ShadowChoreographer.setFrameDelay(FRAME)
        val buffered = LatestStream.written<BridgeTrackBuffered>()
        buffered.write("track", held(0.1))
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val view = View(activity)
        activity.setContentView(view)
        val shown = mutableListOf<BridgeTrackBuffered?>()
        FrameFollowing<BridgeTrackBuffered>(view, show = { shown += it }).follow(buffered.source("track"))
        val looper = shadowOf(Looper.getMainLooper())

        repeat(3) { looper.idleFor(FRAME) }
        assertEquals(listOf<BridgeTrackBuffered?>(held(0.1)), shown)

        buffered.write("track", held(0.5))
        looper.idleFor(FRAME)
        assertEquals(listOf<BridgeTrackBuffered?>(held(0.1), held(0.5)), shown)
    }

    private fun held(end: Double) = BridgeTrackBuffered(listOf(BridgeTrackSpan(0.0, end)))

    /** A View following the held parts of a track whose stream is [counted]. */
    private fun followed(counted: CountedReads): FrameFollowing<BridgeTrackBuffered> {
        val buffered = LatestStream.trackBuffered()
        buffered.fed(CoroutineScope(Dispatchers.Unconfined), onError = {}) { counted }
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val view = View(activity)
        activity.setContentView(view)
        return FrameFollowing<BridgeTrackBuffered>(view, show = {}).also { it.follow(buffered.source("track")) }
    }

    private companion object {
        val FRAME: Duration = Duration.ofMillis(16)
    }
}
