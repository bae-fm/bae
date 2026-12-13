package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseTestApp
import fm.bae.app.COLD_ARTIST
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.MARA_ARTIST
import fm.bae.app.OLDEST_ALBUM
import fm.bae.app.SECOND_OLDEST_ALBUM
import fm.bae.app.VALE_COMPOSER
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the library's ⋮ menu but Libraries, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseTestApp::class, qualifiers = "w411dp-h914dp")
class LibraryMoreMenuInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun aSortChoiceSortsTheAlbums() {
        compose.startOnTheBrowser()

        val counter = compose.counting { compose.chooseInMoreMenu("Title") }

        compose.assertReadsBefore(OLDEST_ALBUM, "Stone Ladle Garden")
        compose.onNodeWithText("Sort by").assertDoesNotExist()
        assertWithinBudget(Interaction.SORT_ALBUMS, counter)
    }

    @Test
    fun theDirectionItemReversesTheAlbumsSort() {
        compose.startOnTheBrowser()

        val counter = compose.counting { compose.chooseInMoreMenu("Descending") }

        compose.assertReadsBefore(OLDEST_ALBUM, SECOND_OLDEST_ALBUM)
        assertWithinBudget(Interaction.REVERSE_ALBUM_SORT, counter)
    }

    @Test
    fun groupByArtistGroupsTheAlbumsUnderTheirArtists() {
        compose.startOnTheBrowser()

        val counter = compose.counting { compose.chooseInMoreMenu("Group by artist") }

        compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
        assertWithinBudget(Interaction.GROUP_BY_ARTIST, counter)
    }

    @Test
    fun aSortChoiceSortsTheArtists() {
        compose.startOnTheBrowser()
        compose.chooseView("Albums", "Artists")

        val counter = compose.counting { compose.chooseInMoreMenu("Albums") }

        compose.assertReadsBefore(COLD_ARTIST, MARA_ARTIST)
        assertWithinBudget(Interaction.SORT_ARTISTS, counter)
    }

    @Test
    fun theDirectionItemReversesTheArtistsSort() {
        compose.startOnTheBrowser()
        compose.chooseView("Albums", "Artists")

        val counter = compose.counting { compose.chooseInMoreMenu("Ascending") }

        compose.assertReadsBefore(COLD_ARTIST, HARBOR_ARTIST)
        assertWithinBudget(Interaction.REVERSE_ARTIST_SORT, counter)
    }

    @Test
    fun aSortChoiceSortsTheComposers() {
        compose.startOnTheBrowser()
        compose.chooseView("Albums", "Composers")

        val counter = compose.counting { compose.chooseInMoreMenu("Works") }

        compose.assertReadsBefore(VALE_COMPOSER, HARBOR_COMPOSER)
        assertWithinBudget(Interaction.SORT_COMPOSERS, counter)
    }

    @Test
    fun theDirectionItemReversesTheComposersSort() {
        compose.startOnTheBrowser()
        compose.chooseView("Albums", "Composers")

        val counter = compose.counting { compose.chooseInMoreMenu("Ascending") }

        compose.assertReadsBefore(VALE_COMPOSER, HARBOR_COMPOSER)
        assertWithinBudget(Interaction.REVERSE_COMPOSER_SORT, counter)
    }

    @Test
    fun shuffleLibraryPlaysTheLibrary() {
        compose.startOnTheBrowser()

        val counter =
            compose.counting {
                compose.onNodeWithContentDescription("More options").performClick()
                compose.waitForIdle()
                compose.onNodeWithText("Settings").assertDoesNotExist()
                compose.clickText("Shuffle library")
                compose.waitUntilATrackPlays()
            }

        compose.onNode(hasContentDescription("Now playing, ", substring = true)).assertIsDisplayed()
        assertWithinBudget(Interaction.SHUFFLE_LIBRARY, counter)
    }
}
