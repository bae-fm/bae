package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseTestApp
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the search bar, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseTestApp::class, qualifiers = "w411dp-h914dp")
class LibrarySearchInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun startInSearch() {
        compose.startOnTheBrowser()
        compose.openSearch()
    }

    private fun search(text: String) {
        startInSearch()
        compose.typeInSearch(text)
    }

    @Test
    fun typingShowsEachKindOfResult() {
        startInSearch()

        val counter =
            compose.counting {
                compose.typeInSearch("harbor")
                compose.waitUntilShown(HARBOR_WORK)
            }

        listOf("Albums", "Artists", "Tracks", "Composers", "Works", HARBOR_TRACK, "2 works", "3 albums")
            .forEach { compose.onNodeWithText(it).assertIsDisplayed() }
        compose.onNodeWithText(NEWEST_ALBUM).assertDoesNotExist()
        assertWithinBudget(Interaction.TYPE_SEARCH, counter)
    }

    @Test
    fun typingWhatNothingMatchesSaysSo() {
        startInSearch()

        val counter =
            compose.counting {
                compose.typeInSearch("zzz")
                compose.waitUntilShown("No results for zzz")
            }

        compose.onNodeWithText("No results for zzz").assertIsDisplayed()
        assertWithinBudget(Interaction.TYPE_SEARCH_WITHOUT_RESULTS, counter)
    }

    @Test
    fun clearShowsTheLibraryAgainUnderTheField() {
        search("harbor")

        val counter =
            compose.counting { compose.onNodeWithContentDescription("Clear search").performClick() }

        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        compose.onNodeWithText(HARBOR_WORK).assertDoesNotExist()
        compose.onNode(hasSetTextAction()).assertIsDisplayed()
        assertWithinBudget(Interaction.CLEAR_SEARCH, counter)
    }

    @Test
    fun theArrowClosesSearch() {
        search("harbor")

        val counter =
            compose.counting { compose.onNodeWithContentDescription("Close search").performClick() }

        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        compose.onNode(hasSetTextAction()).assertDoesNotExist()
        assertWithinBudget(Interaction.CLOSE_SEARCH, counter)
    }

    @Test
    fun backClosesSearch() {
        search("harbor")

        val counter =
            compose.counting {
                compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
            }

        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        compose.onNode(hasSetTextAction()).assertDoesNotExist()
        assertWithinBudget(Interaction.BACK_FROM_SEARCH, counter)
    }
}
