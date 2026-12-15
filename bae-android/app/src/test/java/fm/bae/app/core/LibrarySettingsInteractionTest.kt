package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Library page of Settings, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class LibrarySettingsInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryRowOpensTheLibrarysName() {
        compose.startOnTheLibrary()
        compose.openSettings()

        val counter = compose.counting { compose.clickText("Library") }

        compose.onNodeWithText("Name").assertIsDisplayed()
        compose.onNodeWithText("Ratings").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_LIBRARY_SETTINGS, counter)
    }

    @Test
    fun theNameRowRenamesTheLibrary() {
        val answered = compose.openLibrarySettings()

        val counter =
            compose.counting {
                compose.clickText("Name")
                compose.replaceFieldText("Renamed Library")
                // The app takes nothing from core until the rename and the sync pass it starts have ended. Core does
                // not count a pass as its own work, so the app would otherwise take the pass's values between the
                // rename's in an order that differs from run to run.
                compose.unregisterIdlingResource(answered)
                compose.onNodeWithText("Rename").performClick()
                compose.waitUntilGone(hasSetTextAction())
                awaitSync(checkNotNull(AppSessionHolder.currentSession()).appHandle)
                compose.registerIdlingResource(answered)
                compose.waitUntilShows(hasText("Renamed Library"))
                // The change's row ends as done once sync has published it, which the interaction includes.
                compose.waitUntilShows(hasText("Dismiss"))
            }

        compose.onNodeWithText("Renamed Library").assertIsDisplayed()
        assertWithinBudget(Interaction.RENAME_LIBRARY, counter)
    }

    @Test
    fun aRatingRowOffersTheSystemsAndShowsTheOnePicked() {
        compose.openLibrarySettings()

        val counter =
            compose.counting {
                compose.clickText("Albums")
                compose.clickText("Heart")
                compose.waitUntilShows(hasText("Heart"))
            }

        compose.onNodeWithText("Heart").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_RATING_SYSTEM, counter)
    }

    @Test
    fun theSyncRowOpensTheSyncPage() {
        compose.openLibrarySettings()

        val counter = compose.counting { compose.clickText("Sync") }

        compose.onNodeWithText("Status").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_SYNC_FROM_LIBRARY, counter)
    }

    @Test
    fun thePeopleAndDevicesRowOpensThePeoplePage() {
        compose.openLibrarySettings()

        val counter = compose.counting { compose.clickText("People and devices") }

        compose.onNodeWithText("You").assertIsDisplayed()
        compose.onNodeWithText("People").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_PEOPLE, counter)
    }

    @Test
    fun dismissRemovesTheFinishedRenameFromTheChangesBox() {
        compose.openLibrarySettings()
        compose.clickText("Name")
        compose.replaceFieldText("Renamed Library")
        compose.clickText("Rename")
        compose.waitUntilShows(hasText("Rename the library to Renamed Library"))
        compose.waitUntilShows(hasText("Dismiss"))
        compose.awaitSync()

        val counter = compose.counting { compose.clickText("Dismiss") }

        compose.onNodeWithText("Changes from this device").assertDoesNotExist()
        assertWithinBudget(Interaction.DISMISS_ADMIN_CHANGE, counter)
    }
}
