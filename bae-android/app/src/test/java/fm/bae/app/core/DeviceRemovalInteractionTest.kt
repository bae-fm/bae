package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction that removes a second device of the person's own, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class DeviceRemovalInteractionTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private lateinit var device: JoiningDevice

    @Test
    fun removeInADevicesMenuAsksFirst() {
        openDevicesWithASecondDevice()

        val counter = compose.counting { chooseRemove() }

        compose.onNodeWithText("Remove this device?").assertIsDisplayed()
        assertWithinBudget(Interaction.ASK_TO_REMOVE_DEVICE, counter)
    }

    @Test
    fun cancelKeepsTheDevice() {
        openDevicesWithASecondDevice()
        chooseRemove()

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Remove this device?").assertDoesNotExist()
        compose.onNodeWithText(SECOND_DEVICE).assertIsDisplayed()
        assertWithinBudget(Interaction.CANCEL_DEVICE_REMOVAL, counter)
    }

    @Test
    fun removeRemovesTheDevice() {
        openDevicesWithASecondDevice()
        chooseRemove()

        val counter =
            compose.counting {
                compose.clickText("Remove")
                compose.waitUntilGone(hasText(SECOND_DEVICE))
                compose.awaitSync()
            }

        compose.onNodeWithText(SECOND_DEVICE).assertDoesNotExist()
        assertWithinBudget(Interaction.CONFIRM_DEVICE_REMOVAL, counter)
    }

    private fun openDevicesWithASecondDevice() {
        compose.startOnTheLibrary()
        device = JoiningDevice((compose.activity.application as BaeTestApp).diagnostics, folder)
        compose.addOwnDevice(device)
        compose.openPeople()
        compose.clickText("Devices")
        compose.waitForText(SECOND_DEVICE)
    }

    private fun chooseRemove() {
        compose.onNodeWithContentDescription("More").performClick()
        compose.waitForIdle()
        compose.clickText("Remove…")
    }

    @After
    fun closeTheSecondDevice() = device.close()
}
