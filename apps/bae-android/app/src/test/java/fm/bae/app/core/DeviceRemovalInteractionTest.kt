package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class DeviceRemovalInteractionTest : SettingsInteraction() {
    @Test
    fun removeInADevicesMenuAsksFirst() {
        compose.openOwnDevices()

        val counter = compose.counting { compose.chooseDeviceRemoval() }

        compose.onNodeWithText("Remove this device?").assertIsDisplayed()
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.ASK_TO_REMOVE_DEVICE, counter)
    }

    @Test
    fun cancelKeepsTheDevice() {
        compose.openOwnDevices()
        compose.chooseDeviceRemoval()

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Remove this device?").assertDoesNotExist()
        compose.onNodeWithText("Laptop").assertIsDisplayed()
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.CANCEL_DEVICE_REMOVAL, counter)
    }

    @Test
    fun removeRemovesTheDevice() {
        compose.openOwnDevices()
        compose.chooseDeviceRemoval()

        val counter =
            compose.counting {
                compose.clickText("Remove")
                compose.onNodeWithText("Laptop").assertIsDisplayed()
                settings.finishDeviceRemoval(LAPTOP_ID)
            }

        compose.onNodeWithText("Laptop").assertDoesNotExist()
        assertEquals(listOf(SettingsCall.RemoveDevice(LAPTOP_ID)), settings.calls)
        assertWithinBudget(Interaction.CONFIRM_DEVICE_REMOVAL, counter)
    }
}

internal const val LAPTOP_ID = 2uL

internal fun InAppRule.openOwnDevices() {
    openPeople()
    clickText("Devices")
    onNodeWithText("Laptop").assertIsDisplayed()
}

internal fun InAppRule.chooseDeviceRemoval() {
    onNodeWithContentDescription("More").performClick()
    waitForIdle()
    clickText("Remove…")
}
