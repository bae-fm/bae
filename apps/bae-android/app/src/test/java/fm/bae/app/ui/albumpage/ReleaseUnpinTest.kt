package fm.bae.app.ui.albumpage

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.diagnosticDetail
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeSettings
import fm.bae.app.fakecore.FakeTransfers
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/**
 * Unpinning from the album page with the dialog's box ticked saves the setting first, and a setting that can't be
 * saved leaves the release pinned, saying why. [fm.bae.app.core.AlbumPinInteractionTest] tests the unpin itself.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class ReleaseUnpinTest {
    private companion object {
        val NOTHING_CHANGED = DisplayError("nothing changed")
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

    @Test
    fun anUnpinThatRanOnNoReleaseSaysSo() {
        val handle = RecordingHandle(unpinned = emptyList())
        val unpin = unpin(handle)

        unpin.unpin("rel-1", stopAsking = false)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf("unpin rel-1"), handle.calls)
        assertEquals(NOTHING_CHANGED, unpin.error)
    }

    private fun unpin(handle: RecordingHandle) =
        ReleaseUnpin(
            appHandle = handle,
            errors = TestErrorDisplays,
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            nothingChanged = NOTHING_CHANGED,
        )

    private data object TestErrorDisplays : ErrorDisplays {
        override fun display(reason: BridgePlaybackErrorReason): DisplayError = error("no playback failure shows here")

        override fun display(error: BridgeException) = DisplayError("couldn't unpin", error.diagnosticDetail)

        override fun display(outcome: BridgeSyncRetryOutcome): DisplayError? = null

        override fun display(outcome: BridgePlayOutcome): DisplayError? = null
    }

    private class RecordingHandle(
        settingFailure: BridgeException? = null,
        /** What an unpin answers in place of the releases it was asked about, when a test sets it. */
        unpinned: List<String>? = null,
        val calls: MutableList<String> = mutableListOf(),
    ) : FakeAppHandle(settings = RecordingSettings(calls, settingFailure)) {
        private val area =
            object : FakeTransfers() {
                override suspend fun unpinReleases(releaseIds: List<String>): List<String> {
                    calls.add("unpin ${releaseIds.joinToString()}")
                    return unpinned ?: releaseIds
                }
            }

        override fun transfers() = area
    }

    private class RecordingSettings(
        private val calls: MutableList<String>,
        private val settingFailure: BridgeException?,
    ) : FakeSettings() {
        override suspend fun setAskBeforeUnpinning(enabled: Boolean) {
            calls.add("ask $enabled")
            settingFailure?.let { throw it }
        }
    }
}
