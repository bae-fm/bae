package fm.bae.app.core

import android.content.Intent
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.platform.app.InstrumentationRegistry
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseTestApp
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.activity.EXTRA_SHORTCUT_ACTION
import fm.bae.app.activity.MainActivity
import fm.bae.app.activity.ShortcutAction
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the library's header, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseTestApp::class, qualifiers = "w411dp-h914dp")
class LibraryHeaderInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theHeadingsMenuShowsTheArtists() {
        compose.startOnTheBrowser()

        val counter =
            compose.counting {
                compose.clickText("Albums")
                compose.onNodeWithText("Composers").assertIsDisplayed()
                compose.onNodeWithText("Playlists").assertDoesNotExist()
                compose.clickText("Artists")
            }

        compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
        compose.onNodeWithText("3 albums").assertIsDisplayed()
        compose.onNodeWithText("Albums").assertDoesNotExist()
        assertWithinBudget(Interaction.SHOW_ARTISTS, counter)
    }

    @Test
    fun theHeadingsMenuShowsTheComposers() {
        compose.startOnTheBrowser()

        val counter = compose.counting { compose.chooseView("Albums", "Composers") }

        compose.onNodeWithText(HARBOR_COMPOSER).assertIsDisplayed()
        compose.onNodeWithText("2 works").assertIsDisplayed()
        assertWithinBudget(Interaction.SHOW_COMPOSERS, counter)
    }

    @Test
    fun theHeadingsMenuShowsTheAlbumsAgain() {
        compose.startOnTheBrowser()
        compose.chooseView("Albums", "Artists")

        val counter = compose.counting { compose.chooseView("Artists", "Albums") }

        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.SHOW_ALBUMS, counter)
    }

    @Test
    fun theSearchButtonOpensTheSearchField() {
        compose.startOnTheBrowser()

        val counter = compose.counting { compose.openSearch() }

        compose.onNode(hasSetTextAction()).assertIsFocused()
        compose.onNodeWithContentDescription("Close search").assertIsDisplayed()
        // The library's view stays under the field until the person types.
        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_SEARCH, counter)
    }

    @Test
    fun theSearchShortcutReturnsToTheLibraryWithSearchOpen() {
        compose.startOnTheBrowser()
        compose.onNodeWithText(NEWEST_ALBUM).performClick()
        compose.waitForIdle()

        val activity = compose.activity
        // The compose rule follows the activity by its intent's action and categories, so the shortcut's intent keeps them.
        val intent = Intent(activity.intent).putExtra(EXTRA_SHORTCUT_ACTION, ShortcutAction.SEARCH.extraValue)

        val counter =
            compose.counting {
                compose.runOnUiThread { InstrumentationRegistry.getInstrumentation().callActivityOnNewIntent(activity, intent) }
            }

        compose.onNode(hasSetTextAction()).assertIsFocused()
        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_SEARCH_SHORTCUT, counter)
    }
}
