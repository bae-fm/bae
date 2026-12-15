@file:OptIn(androidx.compose.ui.test.ExperimentalTestApi::class)

package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Storage screen and the releases it lists, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class StorageInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun openStorage() {
        compose.startOnTheLibrary()
        compose.openSettings()
        compose.clickText("Storage")
        compose.waitForText("Keep up to")
    }

    @Test
    fun theStorageRowShowsWhatThePhoneKeeps() {
        compose.startOnTheLibrary()
        compose.openSettings()

        val counter =
            compose.counting {
                compose.clickText("Storage")
                compose.waitForText("Keep up to")
            }

        compose.onNodeWithText("Clear cache").assertIsDisplayed()
        compose.onNodeWithText("Releases").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_STORAGE, counter)
    }

    @Test
    fun theKeepUpToRowOffersSizesAndShowsTheOnePicked() {
        openStorage()
        val unselected = !isSelected() and isSelectable()

        val counter =
            compose.counting {
                compose.clickText("Keep up to")
                val choice = compose.onAllNodes(unselected)[0]
                val label =
                    checkNotNull(choice.fetchSemanticsNode().config.getOrNull(SemanticsProperties.Text)) {
                        "the size's radio shows a text"
                    }.joinToString { it.text }
                choice.performClick()
                compose.waitUntilDoesNotExist(isSelectable(), HANG_GUARD_MS)
                compose.waitUntilShows(hasText(label))
                // The pick is a write, whose sync pass changes the sizes the screen shows.
                compose.awaitSync()
            }

        assertWithinBudget(Interaction.SET_CACHE_LIMIT, counter)
    }

    @Test
    fun theSwitchChangesWhetherUnpinningAsksFirst() {
        openStorage()

        val counter = compose.counting { compose.toggle("Ask before unpinning") }

        assertWithinBudget(Interaction.TOGGLE_ASK_BEFORE_UNPINNING, counter)
    }

    @Test
    fun theReleasesRowListsTheLibrarysReleases() {
        openStorage()

        val counter =
            compose.counting {
                compose.clickText("Releases")
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText("Not pinned").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_RELEASES, counter)
    }

    @Test
    fun theNotPinnedFilterListsTheReleasesNoDeviceHasPinned() {
        openStorage()
        compose.clickText("Releases")
        compose.waitForText(TWELVE_DISC_ALBUM)

        val counter =
            compose.counting {
                compose.clickText("Not pinned")
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertIsDisplayed()
        assertWithinBudget(Interaction.FILTER_RELEASES, counter)
    }

    @Test
    fun cancelClosesTheKeepUpToDialog() {
        openStorage()
        compose.clickText("Keep up to")

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Cancel").assertDoesNotExist()
        assertWithinBudget(Interaction.CANCEL_CACHE_LIMIT, counter)
    }

    @Test
    fun thePinnedFilterListsNoReleaseWhileNoneIsPinned() {
        openStorage()
        compose.clickText("Releases")
        compose.waitForText(TWELVE_DISC_ALBUM)

        val counter =
            compose.counting {
                compose.clickText("Pinned")
                compose.waitForText("No releases")
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertDoesNotExist()
        assertWithinBudget(Interaction.FILTER_PINNED_RELEASES, counter)
    }

    @Test
    fun theAllFilterListsEveryReleaseAgain() {
        openStorage()
        compose.clickText("Releases")
        compose.waitForText(TWELVE_DISC_ALBUM)
        compose.clickText("Pinned")
        compose.waitForText("No releases")

        val counter =
            compose.counting {
                compose.clickText("All")
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText("No releases").assertDoesNotExist()
        assertWithinBudget(Interaction.FILTER_ALL_RELEASES, counter)
    }
}
