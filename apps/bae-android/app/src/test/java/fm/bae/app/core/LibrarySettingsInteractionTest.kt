package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeRatedItems
import uniffi.bae_bridge_settings.BridgeRatingSystem

/** Each interaction with the Library page of Settings, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class LibrarySettingsInteractionTest : SettingsInteraction() {
    @Test
    fun theLibraryRowOpensTheLibrarysName() {
        compose.openSettings()

        val counter = compose.counting { compose.clickText("Library") }

        compose.onNodeWithText("Name").assertIsDisplayed()
        compose.onNodeWithText("Ratings").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_LIBRARY_SETTINGS, counter)
    }

    @Test
    fun theNameRowRenamesTheLibrary() {
        compose.openLibrarySettings()

        val counter =
            compose.counting {
                compose.clickText("Name")
                compose.replaceFieldText("Renamed Library")
                compose.clickText("Rename")
                compose.waitUntilShows(hasText("Renamed Library"))
                compose.waitUntilShows(hasText("Dismiss"))
            }

        compose.onNodeWithText("Renamed Library").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.LibraryName("Renamed Library")), settings.calls)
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
        assertEquals(listOf(SettingsCall.RatingSystem(BridgeRatedItems.ALBUMS, BridgeRatingSystem.HEART)), settings.calls)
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

        val counter = compose.counting { compose.clickText("Dismiss") }

        compose.onNodeWithText("Changes from this device").assertDoesNotExist()
        assertEquals(SettingsCall.Acknowledge(SettingsLibrary.RENAME_OPERATION), settings.calls.last())
        assertWithinBudget(Interaction.DISMISS_ADMIN_CHANGE, counter)
    }
}
