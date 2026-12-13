package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseTestApp
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.HARBOR_OTHER_TRACK
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with search's results, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseTestApp::class, qualifiers = "w411dp-h914dp")
class SearchResultsInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun showResults() {
        compose.startOnTheBrowser()
        compose.openSearch()
        compose.typeInSearch("harbor")
        compose.waitUntilShown(HARBOR_WORK)
    }

    /** The result row that shows [text] and [detail]. */
    private fun row(
        text: String,
        detail: String,
    ) = compose.onNode(hasText(text) and hasText(detail) and hasClickAction())

    private fun openedFromSearch(
        interaction: Interaction,
        open: () -> Unit,
        shows: List<String>,
    ) {
        val counter =
            compose.counting {
                open()
                compose.waitForIdle()
                shows.forEach { compose.waitUntilShown(it) }
            }

        shows.forEach { compose.onNodeWithText(it).assertIsDisplayed() }
        compose.assertOnAPage()
        assertWithinBudget(interaction, counter)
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
            listOf("Night Kettle Ferry"),
        )
    }

    @Test
    fun aComposersRowOpensTheComposer() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_COMPOSER,
            { row(HARBOR_COMPOSER, "2 works").performClick() },
            listOf("Tide Ledger Studies"),
        )
    }

    @Test
    fun aWorksRowOpensTheWork() {
        showResults()

        openedFromSearch(
            Interaction.OPEN_SEARCH_WORK,
            { row(HARBOR_WORK, HARBOR_COMPOSER).performClick() },
            listOf(HARBOR_ALBUM),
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

        val counter =
            compose.counting { compose.onNodeWithText(HARBOR_TRACK).performTouchInput { longClick() } }

        compose.onNodeWithText("Play").assertIsDisplayed()
        compose.onNodeWithText("Go to album").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_SEARCH_TRACK_MENU, counter)
    }

    @Test
    fun aTracksPlayItemPlaysIt() {
        showResults()
        compose.onNodeWithText(HARBOR_TRACK).performTouchInput { longClick() }
        compose.waitForIdle()

        val counter =
            compose.counting {
                compose.onNodeWithText("Play").performClick()
                compose.waitUntilATrackPlays()
            }

        compose.onNode(hasContentDescription("Now playing, $HARBOR_TRACK", substring = true)).assertIsDisplayed()
        assertWithinBudget(Interaction.PLAY_SEARCH_TRACK, counter)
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
