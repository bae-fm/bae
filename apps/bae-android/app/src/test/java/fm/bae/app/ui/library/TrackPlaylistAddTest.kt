package fm.bae.app.ui.library

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LiveValueStore
import fm.bae.app.data.RecordingPlaylistRead
import fm.bae.app.ui.tracks.TrackPlaylistAdd
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/** When a track's menu offers Add to playlist…: unless the can-create read says the person can make no playlist. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class TrackPlaylistAddTest {
    private val reads = mutableListOf<RecordingPlaylistRead<Boolean>>()
    private val canCreate =
        LiveValueStore(
            openRead = { RecordingPlaylistRead<Boolean>().also(reads::add) },
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
        )
    private val add = TrackPlaylistAdd(canCreate)

    @Test
    fun theMenuOffersTheItemWhileThePlaylistsAreRead() {
        canCreate.activate()

        assertTrue(add.offered)
    }

    @Test
    fun theMenuOffersTheItemAfterTheReadFailedSoTheSheetShowsTheFailure() {
        canCreate.activate()
        reads.single().fail(BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed"))
        shadowOf(Looper.getMainLooper()).idle()

        assertTrue(add.offered)
    }

    @Test
    fun theMenuOffersTheItemWhenThePersonCanMakePlaylists() {
        canCreate.activate()
        reads.single().emit(true)
        shadowOf(Looper.getMainLooper()).idle()

        assertTrue(add.offered)
    }

    @Test
    fun theMenuLeavesTheItemOutWhenThePersonCanMakeNoPlaylist() {
        canCreate.activate()
        reads.single().emit(false)
        shadowOf(Looper.getMainLooper()).idle()

        assertFalse(add.offered)
    }
}
