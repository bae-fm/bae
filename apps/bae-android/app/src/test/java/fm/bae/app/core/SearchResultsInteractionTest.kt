package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseFakeApp
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.HARBOR_OTHER_TRACK
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.playback.playbackValues
import fm.bae.app.playback.playingState
import fm.bae.app.ui.work.BudgetedInteraction
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with search's results, in the app's own activity on a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseFakeApp::class, qualifiers = "w411dp-h914dp")
class SearchResultsInteractionTest : InteractionOnFake() {
    private fun showResults() {
        openLibrary(NEWEST_ALBUM)
        compose.openSearch()
        compose.typeInSearch(BrowseLibrary.SEARCH_QUERY)
        compose.waitUntilShown(HARBOR_WORK)
    }

    /** The result row that shows [text] and [detail]. */
    private fun row(
        text: String,
        detail: String,
    ) = compose.onNode(hasText(text) and hasText(detail) and hasClickAction())

    /** Opens a page with [open] and checks that it shows each of [shows] and that the page's own reads asked [asked]. */
    private fun openedFromSearch(
        interaction: BudgetedInteraction,
        open: () -> Unit,
        shows: List<String>,
        asked: () -> Unit = {},
    ) {
        perform(
            interaction,
            action = {
                open()
                compose.waitForIdle()
                shows.forEach { compose.waitUntilShown(it) }
            },
            shows = {
                shows.forEach { compose.onNodeWithText(it).assertIsDisplayed() }
                compose.assertOnAPage()
                asked()
            },
        )
    }

    @Test
    fun anAlbumsRowOpensTheAlbum() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_ALBUM,
            { row(HARBOR_ALBUM, HARBOR_ARTIST).performClick() },
            listOf(HARBOR_TRACK, HARBOR_OTHER_TRACK),
        )
    }

    @Test
    fun anArtistsRowOpensTheArtist() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_ARTIST,
            { row(HARBOR_ARTIST, "3 albums").performClick() },
            listOf(HARBOR_ALBUM),
            asked = { assertEquals(BrowseLibrary.personId(HARBOR_ARTIST), handle.people().personHeadsRead.last()) },
        )
    }

    @Test
    fun aComposersRowOpensTheComposer() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_COMPOSER,
            { row(HARBOR_COMPOSER, "2 works").performClick() },
            listOf(HARBOR_WORK),
            asked = { assertEquals(BrowseLibrary.personId(HARBOR_COMPOSER), handle.people().personHeadsRead.last()) },
        )
    }

    @Test
    fun aWorksRowOpensTheWork() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_WORK,
            { row(HARBOR_WORK, HARBOR_COMPOSER).performClick() },
            listOf(HARBOR_ALBUM),
            asked = { assertEquals(BrowseLibrary.workId(HARBOR_WORK), handle.people().workHeadsRead.last()) },
        )
    }

    @Test
    fun aTracksRowOpensItsAlbum() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_TRACK,
            { compose.onNodeWithText(HARBOR_TRACK).performClick() },
            listOf(HARBOR_TRACK, HARBOR_OTHER_TRACK),
        )
    }

    @Test
    fun aLongPressOnATrackShowsItsMenu() {
        showResults()

        perform(
            Interaction.OPEN_SEARCH_TRACK_MENU,
            action = { compose.onNodeWithText(HARBOR_TRACK).performTouchInput { longClick() } },
            shows = {
                compose.onNodeWithText("Play").assertIsDisplayed()
                compose.onNodeWithText("Go to album").assertIsDisplayed()
            },
        )
    }

    @Test
    fun aTracksPlayItemPlaysIt() {
        showResults()
        compose.onNodeWithText(HARBOR_TRACK).performTouchInput { longClick() }
        compose.waitForIdle()

        perform(
            Interaction.PLAY_SEARCH_TRACK,
            action = {
                compose.onNodeWithText("Play").performClick()
                handle.playback.playbackValues.deliver(
                    playbackValues(
                        playingState(
                            trackId = BrowseLibrary.trackId(HARBOR_ALBUM),
                            title = HARBOR_TRACK,
                            albumId = BrowseLibrary.albumId(HARBOR_ALBUM),
                            releaseId = BrowseLibrary.releaseId(HARBOR_ALBUM),
                            albumTitle = HARBOR_ALBUM,
                        ),
                    ),
                )
            },
            shows = {
                compose.onNode(hasContentDescription("Now playing, $HARBOR_TRACK", substring = true)).assertIsDisplayed()
                val (releaseId, startTrackId) = handle.playback.playReleaseCalls.single()
                assertEquals(BrowseLibrary.releaseId(HARBOR_ALBUM), releaseId)
                assertEquals(BrowseLibrary.trackId(HARBOR_ALBUM), startTrackId)
            },
        )
    }

    @Test
    fun aTracksGoToAlbumItemOpensItsAlbum() {
        showResults()
        compose.onNodeWithText(HARBOR_TRACK).performTouchInput { longClick() }
        compose.waitForIdle()

        openedFromSearch(
            Interaction.GO_TO_SEARCH_TRACK_ALBUM,
            { compose.onNodeWithText("Go to album").performClick() },
            listOf(HARBOR_TRACK, HARBOR_OTHER_TRACK),
        )
    }
}
