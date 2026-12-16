package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.fakecore.SettingsLibrary.LAPTOP_ID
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

        perform(Interaction.ASK_TO_REMOVE_DEVICE, action = { compose.chooseFromMoreMenu("Remove…") }) {
            compose.onNodeWithText("Remove this device?").assertExists()
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    @Test
    fun cancelKeepsTheDevice() {
        compose.openOwnDevices()
        compose.chooseFromMoreMenu("Remove…")

        perform(Interaction.CANCEL_DEVICE_REMOVAL, action = { compose.clickText("Cancel") }) {
            compose.onNodeWithText("Remove this device?").assertDoesNotExist()
            compose.onNodeWithText("Laptop").assertExists()
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    @Test
    fun removeRemovesTheDevice() {
        compose.openOwnDevices()
        compose.chooseFromMoreMenu("Remove…")

        perform(
            Interaction.CONFIRM_DEVICE_REMOVAL,
            action = {
                compose.clickText("Remove")
                compose.onNodeWithText("Laptop").assertExists()
                settings.finishLaptopRemoval()
            },
        ) {
            compose.onNodeWithText("Laptop").assertDoesNotExist()
            assertEquals(listOf(SettingsCall.RemoveDevice(LAPTOP_ID)), settings.calls)
        }
    }
}

internal fun InAppRule.openOwnDevices() {
    openPeople()
    clickText("Devices")
    onNodeWithText("Laptop").assertExists()
}
