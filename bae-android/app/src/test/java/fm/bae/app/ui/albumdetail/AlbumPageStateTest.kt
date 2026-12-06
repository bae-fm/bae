package fm.bae.app.ui.albumdetail

import fm.bae.app.BridgeFixtures
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.Requested
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge.BridgeAlbumDetailRequest
import uniffi.bae_bridge.BridgeAlbumHead
import uniffi.bae_bridge.BridgeAlbumReleaseChoices
import uniffi.bae_bridge.BridgeAlbumTrackList
import uniffi.bae_bridge.BridgeErrorCategory
import uniffi.bae_bridge.BridgeException
import uniffi.bae_bridge.BridgeRelease

/** The album page draws once its four reads answer what it shows now, and says why when one fails. */
class AlbumPageStateTest {
    private val album = BridgeFixtures.album(id = "alb-1")
    private val page = BridgeFixtures.albumDetail(album)

    private val request = BridgeAlbumDetailRequest(albumId = album.id, chosenReleaseId = null, trackId = null)
    private val otherRequest = request.copy(chosenReleaseId = "rel-other")

    private fun <Id, V> answered(
        value: V,
        answers: Id,
    ) = LiveQueryState.Answered(Requested(answers, value))

    private fun <V> answered(value: V) = answered(value, request)

    private fun state(
        shown: BridgeAlbumDetailRequest = request,
        head: LiveQueryState<Requested<String, BridgeAlbumHead>?> = answered(page.head, album.id),
        choices: LiveQueryState<Requested<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>?> = answered(page.choices),
        release: LiveQueryState<Requested<BridgeAlbumDetailRequest, BridgeRelease>?> = answered(page.release),
        trackList: LiveQueryState<Requested<BridgeAlbumDetailRequest, BridgeAlbumTrackList>?> = answered(page.trackList),
    ) = albumPageState(shown, head, choices, release, trackList)

    @Test
    fun theFourAnswersMakeThePage() {
        assertEquals(LiveQueryState.Answered(page), state())
    }

    @Test
    fun theHeadOfAnotherAlbumIsNotThisAlbumsPage() {
        assertEquals(LiveQueryState.Waiting, state(head = answered(page.head, "alb-2")))
    }

    @Test
    fun aReadThatAnswersAnotherReleaseWaits() {
        assertEquals(LiveQueryState.Waiting, state(trackList = answered(page.trackList, otherRequest)))
        assertEquals(LiveQueryState.Waiting, state(choices = answered(page.choices, otherRequest)))
        assertEquals(LiveQueryState.Waiting, state(release = answered(page.release, otherRequest)))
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
