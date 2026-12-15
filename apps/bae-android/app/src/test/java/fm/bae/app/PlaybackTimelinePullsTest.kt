package fm.bae.app

import android.os.Looper
import fm.bae.app.playback.FakeAppHandle
import fm.bae.app.playback.playbackValues
import fm.bae.app.playback.playingState
import fm.bae.app.playback.timeline
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge_playback.BridgeTimelinePoint
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/** An open library pulls the playback timeline into the player that Media3 shows the position of. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PlaybackTimelinePullsTest {
    @Test
    fun aPulledTimelineMovesThePlayersPosition() {
        val handle =
            object : FakeAppHandle() {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val session = openTestLibrary(handle)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        session.wireUp(scope, testStartSubscriptions(handle))

        handle.playback.playbackValues.deliver(playbackValues(playingState(trackId = "track-1")))
        shadowOf(Looper.getMainLooper()).idle()
        handle.playback.playbackTimeline.deliver(timeline(BridgeTimelinePoint("track-1", 42_000, 180_000uL, false, 0, 0uL)))
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(42_000L, session.playback.contentPosition)

        session.disposeOnMain(scope)
        scope.cancel()
    }

    @Test
    fun aFailedTimelinePullShowsItsError() {
        val handle =
            object : FakeAppHandle() {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val session = openTestLibrary(handle)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        session.wireUp(scope, testStartSubscriptions(handle))

        handle.playback.playbackTimeline.fail(BridgeException.Diagnostic(BridgeErrorCategory.Internal, "timeline read failed"))
        shadowOf(Looper.getMainLooper()).idle()

        val shown = runBlocking { withTimeout(HANG_GUARD) { session.messages.messages.first() } }
        assertEquals(DisplayError("failed", "timeline read failed"), shown.error)

        session.disposeOnMain(scope)
        scope.cancel()
    }
}
