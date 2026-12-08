package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with People and devices and its dialogs, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class MembersInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun openPeople() {
        compose.openLibrarySettings()
        compose.clickText("People and devices")
    }

    @Test
    fun theNameRowRenamesThePerson() {
        openPeople()

        val counter =
            compose.counting {
                compose.clickText("Name")
                compose.replaceFieldText("Renamed Person")
                compose.clickText("Save")
                compose.waitUntilShows(hasText("Renamed Person"))
            }

        compose.onNodeWithText("Renamed Person").assertIsDisplayed()
        assertWithinBudget(Interaction.RENAME_PERSON, counter)
    }

    @Test
    fun theListeningHistoryRowOffersWhoSeesPlaysAndShowsTheOnePicked() {
        openPeople()

        val counter =
            compose.counting {
                compose.clickText("Listening history")
                compose.clickText("Everyone")
                compose.waitUntilShows(hasText("Everyone"))
            }

        compose.onNodeWithText("Everyone").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_LISTENING_HISTORY, counter)
    }

    @Test
    fun theDevicesRowOpensThePersonsDevices() {
        openPeople()

        val counter = compose.counting { compose.clickText("Devices") }

        compose.onNodeWithText("Your devices").assertIsDisplayed()
        compose.onNodeWithText("This device").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_DEVICES, counter)
    }

    @Test
    fun theAddDeviceRowShowsTheCodeToScan() {
        openPeople()
        compose.clickText("Devices")

        val counter =
            compose.counting {
                compose.clickText("Add device")
                compose.waitForText("Scan or enter the code on the new device.")
            }

        compose.onNodeWithText("Add a device").assertIsDisplayed()
        assertWithinBudget(Interaction.ADD_DEVICE, counter)
    }

    @Test
    fun doneClosesTheAddDeviceDialog() {
        openPeople()
        compose.clickText("Devices")
        compose.clickText("Add device")
        compose.waitForText("Scan or enter the code on the new device.")

        val counter = compose.counting { compose.clickText("Done") }

        compose.onNodeWithText("Add a device").assertDoesNotExist()
        assertWithinBudget(Interaction.CLOSE_ADD_DEVICE, counter)
    }

    @Test
    fun theInviteRowOpensTheInviteForm() {
        openPeople()

        val counter = compose.counting { compose.clickText("Invite") }

        compose.onNodeWithText("Invite a person").assertIsDisplayed()
        compose.onNodeWithText("Create invite").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_INVITE, counter)
    }
}
