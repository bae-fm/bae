package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.height
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseTestApp
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * Each interaction with the library's album grid but opening an album, in the app's own activity on the real core.
 * [AlbumDetailOpensTest] opens an album from its card.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseTestApp::class, qualifiers = "w411dp-h914dp")
class LibraryGridInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun aScrollShrinksTheHeading() {
        compose.startOnTheBrowser()
        val fullHeight = compose.onNodeWithText("Albums").getUnclippedBoundsInRoot().height

        val counter = compose.counting { compose.list().performTouchInput { swipeUp() } }

        compose.onNodeWithText(NEWEST_ALBUM).assertDoesNotExist()
        assertTrue(compose.onNodeWithText("Albums").getUnclippedBoundsInRoot().height < fullHeight)
        assertWithinBudget(Interaction.SCROLL_ALBUMS, counter)
    }

    @Test
    fun anArtistsHeadingOpensTheArtist() {
        compose.startOnTheBrowser()
        compose.chooseInMoreMenu("Group by artist")

        val counter = compose.counting { compose.clickText(HARBOR_ARTIST) }

        compose.assertOnAPage()
        compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_GROUP_ARTIST, counter)
    }

    @Test
    fun thePinnedStripOpensItsArtist() {
        compose.startOnTheBrowser()
        compose.chooseInMoreMenu("Group by artist")
        // The first group's second row at the top: its full heading has scrolled away, and the strip is pinned.
        compose.list().performScrollToIndex(3)
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText(HARBOR_ARTIST).performClick() }

        compose.assertOnAPage()
        compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_PINNED_ARTIST, counter)
    }

    @Test
    fun aPullRetriesSyncAndKeepsTheAlbums() {
        compose.startOnTheBrowser()

        val counter =
            compose.counting {
                compose.list().performTouchInput { swipeDown() }
                compose.waitForIdle()
                compose.awaitSync()
            }

        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.PULL_TO_RETRY_SYNC, counter)
    }
}
