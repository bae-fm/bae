package fm.bae.app.ui.albumdetail

import fm.bae.app.BridgeFixtures
import fm.bae.app.data.LiveQueryState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge.BridgeErrorCategory
import uniffi.bae_bridge.BridgeException

/** The album page draws once its four reads answer what it shows now, and says why when one fails. */
class AlbumPageStateTest {
    private val album = BridgeFixtures.album(id = "alb-1")
    private val page = BridgeFixtures.albumDetail(album)

    private fun state(
        albumId: String = album.id,
        head: LiveQueryState<uniffi.bae_bridge.BridgeAlbumHead?> = LiveQueryState.Answered(page.head),
        choices: LiveQueryState<uniffi.bae_bridge.BridgeAlbumReleaseChoices?> = LiveQueryState.Answered(page.choices),
        release: LiveQueryState<uniffi.bae_bridge.BridgeRelease?> = LiveQueryState.Answered(page.release),
        trackList: LiveQueryState<uniffi.bae_bridge.BridgeAlbumTrackList?> = LiveQueryState.Answered(page.trackList),
    ) = albumPageState(albumId, head, choices, release, trackList)

    @Test
    fun theFourAnswersMakeThePage() {
        assertEquals(LiveQueryState.Answered(page), state())
    }

    @Test
    fun theHeadOfAnotherAlbumIsNotThisAlbumsPage() {
        assertEquals(LiveQueryState.Waiting, state(albumId = "alb-2"))
    }

    @Test
    fun theReleaseOfAnotherChoiceWaits() {
        val other = BridgeFixtures.release(id = "rel-other", albumId = album.id)

        assertEquals(LiveQueryState.Waiting, state(release = LiveQueryState.Answered(other)))
    }

    @Test
    fun aReadStillWaitingKeepsThePageWaiting() {
        assertEquals(LiveQueryState.Waiting, state(trackList = LiveQueryState.Waiting))
    }

    @Test
    fun noChoicesMeansTheLibraryHasNoSuchAlbum() {
        assertEquals(LiveQueryState.Answered(null), state(choices = LiveQueryState.Answered(null)))
    }

    @Test
    fun aFailedReadFailsThePage() {
        val failure = LiveQueryState.Failed(BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed"))

        assertTrue(state(release = failure) is LiveQueryState.Failed)
    }
}
