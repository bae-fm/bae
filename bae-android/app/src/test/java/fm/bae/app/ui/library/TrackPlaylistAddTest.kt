package fm.bae.app.ui.library

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.PlaylistListingStore
import fm.bae.app.data.RecordingPlaylistRead
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeErrorCategory
import uniffi.bae_bridge.BridgeException

/** When a track's menu offers Add to playlist…: unless the playlists read says the person can make no playlist. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class TrackPlaylistAddTest {
    private val reads = mutableListOf<RecordingPlaylistRead>()
    private val playlists =
        PlaylistListingStore(
            open = { RecordingPlaylistRead().also(reads::add) },
            appContext = RuntimeEnvironment.getApplication(),
            errors = NoErrorDisplays,
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
        )
    private val add = TrackPlaylistAdd(playlists)

    @Test
    fun theMenuOffersTheItemWhileThePlaylistsAreRead() {
        playlists.activate()

        assertTrue(add.offered)
    }

    @Test
    fun theMenuOffersTheItemAfterTheReadFailedSoTheSheetShowsTheFailure() {
        playlists.activate()
        reads.single().fail(BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed"))
        shadowOf(Looper.getMainLooper()).idle()

        assertTrue(add.offered)
    }

    @Test
    fun theMenuOffersTheItemWhenThePersonCanMakePlaylists() {
        playlists.activate()
        reads.single().emit(BridgeFixtures.playlistListing(canCreate = true))
        shadowOf(Looper.getMainLooper()).idle()

        assertTrue(add.offered)
    }

    @Test
    fun theMenuLeavesTheItemOutWhenThePersonCanMakeNoPlaylist() {
        playlists.activate()
        reads.single().emit(BridgeFixtures.playlistListing(listed = emptyList(), canCreate = false))
        shadowOf(Looper.getMainLooper()).idle()

        assertFalse(add.offered)
    }
}
