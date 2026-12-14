package fm.bae.app.ui.albumdetail

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.diagnosticDetail
import fm.bae.app.playback.FakeAppHandle
import fm.bae.app.playback.FakeSettings
import fm.bae.app.playback.FakeTransfers
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgePlaybackErrorReason
import uniffi.bae_bridge.BridgeSyncRetryOutcome
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome

/**
 * Unpinning from the album page sends the unpin; when the dialog's box was ticked it sends the
 * setting first, and a setting that can't be saved leaves the release pinned, saying why.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class ReleaseUnpinTest {
    @Test
    fun unpinSendsTheUnpinAlone() {
        val handle = RecordingHandle()
        val unpin = unpin(handle)

        unpin.unpin("rel-1", stopAsking = false)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf("unpin rel-1"), handle.calls)
        assertFalse(unpin.unpinning)
        assertNull(unpin.error)
    }

    @Test
    fun aTickedBoxSendsTheSettingThenTheUnpin() {
        val handle = RecordingHandle()
        val unpin = unpin(handle)

        unpin.unpin("rel-1", stopAsking = true)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf("ask false", "unpin rel-1"), handle.calls)
        assertNull(unpin.error)
    }

    @Test
    fun aSettingThatCantBeSavedLeavesTheReleasePinned() {
        val handle = RecordingHandle(settingFailure = BridgeException.Diagnostic(BridgeErrorCategory.Internal, "disk full"))
        val unpin = unpin(handle)

        unpin.unpin("rel-1", stopAsking = true)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf("ask false"), handle.calls)
        assertFalse(unpin.unpinning)
        assertEquals(DisplayError("couldn't unpin", "disk full"), unpin.error)
    }

    private fun unpin(handle: RecordingHandle) =
        ReleaseUnpin(
            appHandle = handle,
            errors = TestErrorDisplays,
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
        )

    private data object TestErrorDisplays : ErrorDisplays {
        override fun display(reason: BridgePlaybackErrorReason): DisplayError? = null

        override fun display(error: BridgeException) = DisplayError("couldn't unpin", error.diagnosticDetail)

        override fun display(outcome: BridgeSyncRetryOutcome): DisplayError? = null

        override fun display(outcome: BridgePlayOutcome): DisplayError? = null
    }

    private class RecordingHandle(
        settingFailure: BridgeException? = null,
        val calls: MutableList<String> = mutableListOf(),
    ) : FakeAppHandle(settings = RecordingSettings(calls, settingFailure)) {
        override suspend fun unpinReleases(releaseIds: List<String>) {
            calls.add("unpin ${releaseIds.joinToString()}")
        }
    }

    private class RecordingSettings(
        private val calls: MutableList<String>,
        private val settingFailure: BridgeException?,
    ) : FakeSettings() {
        override suspend fun setAskBeforeUnpinning(enabled: Boolean) {
            calls.add("ask $enabled")
            settingFailure?.let { throw it }
        }

        private val area =
            object : FakeTransfers() {
                override suspend fun unpinReleases(releaseIds: List<String>) {
                    calls.add("unpin ${releaseIds.joinToString()}")
                }
            }

        override fun transfers() = area
    }
}
