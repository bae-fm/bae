package fm.bae.app.ui.albumpage

import fm.bae.app.BridgeFixtures
import fm.bae.app.BugReports
import fm.bae.app.data.Library
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.Shown
import fm.bae.app.fakecore.FakeAppHandle
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/** The album page draws once its four reads answer what it shows now, and says why when one fails. */
class AlbumPageStateTest {
    private val album = BridgeFixtures.album(id = "alb-1")
    private val page = BridgeFixtures.albumDetail(album)

    private val request = BridgeAlbumDetailRequest(albumId = album.id, chosenReleaseId = null, trackId = null)
    private val otherRequest = request.copy(chosenReleaseId = "rel-other")

    private fun <Id, V> answered(
        value: V?,
        answers: Id,
    ) = LiveQueryState.Answered(Shown(answers, value))

    private fun <V> answered(value: V?) = answered(value, request)

    private fun state(
        shown: BridgeAlbumDetailRequest = request,
        head: LiveQueryState<BridgeAlbumHead?> = LiveQueryState.Answered(page.head),
        choices: LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices?>?> = answered(page.choices),
        release: LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeRelease?>?> = answered(page.release),
        trackList: LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeAlbumTrackList?>?> = answered(page.trackList),
    ) = albumPageState(shown, head, choices, release, trackList)

    @Test
    fun theFourAnswersMakeThePage() {
        assertEquals(LiveQueryState.Answered(page), state())
    }

    @Test
    fun aHeadStillWaitingIsNotThisAlbumsPage() {
        assertEquals(LiveQueryState.Waiting, state(head = LiveQueryState.Waiting))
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
    fun anEmptyAnswerWithoutARequestCannotClearThePage() {
        assertEquals(LiveQueryState.Waiting, state(choices = LiveQueryState.Answered(null)))
    }

    @Test
    fun aMissingAlbumFromAnEarlierRequestCannotClearThePage() =
        runBlocking {
            assertEquals(LiveQueryState.Waiting, state(choices = missingChoices(otherRequest)))
        }

    @Test
    fun noChoicesMeansTheLibraryHasNoSuchAlbum() =
        runBlocking {
            assertEquals(LiveQueryState.Answered(null), state(choices = missingChoices(request)))
        }

    private suspend fun missingChoices(
        request: BridgeAlbumDetailRequest,
    ): LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices?>?> {
        val read = Library(FakeAppHandle(), BugReports()).albumReleaseChoices()
        return try {
            read.setId(request)
            LiveQueryState.Answered(read.next().value)
        } finally {
            read.cancel()
        }
    }

    @Test
    fun aFailedReadFailsThePage() {
        val failure = LiveQueryState.Failed(BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed"))

        assertTrue(state(release = failure) is LiveQueryState.Failed)
    }
}
