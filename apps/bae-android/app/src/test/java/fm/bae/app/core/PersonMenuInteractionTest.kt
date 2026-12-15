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

/**
 * The person's menu in the library's header, and its choices that add a device or invite someone, in the app's own
 * activity over the fake core. The tests of the screens its other choices open perform those.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonMenuInteractionTest : SettingsInteraction() {
    private fun openMenu() {
        compose.onNodeWithContentDescription("Your menu").performClick()
        compose.waitForIdle()
    }

    @Test
    fun thePictureOpensThePersonsMenu() =
        perform(
            Interaction.OPEN_PERSON_MENU,
            action = { compose.onNodeWithContentDescription("Your menu").performClick() },
            shows = {
                listOf("Add device", "Invite someone", "Playlists", "History", "Settings")
                    .forEach { compose.onNodeWithText(it).assertIsDisplayed() }
            },
        )

    @Test
    fun addDeviceShowsTheCodeToScan() {
        openMenu()
        perform(
            Interaction.ADD_DEVICE_FROM_MENU,
            action = { compose.onNodeWithText("Add device").performClick() },
            shows = {
                compose.onNodeWithText("Add a device").assertIsDisplayed()
                compose.onNodeWithText("Scan or enter the code on the new device.").assertIsDisplayed()
                assertEquals(listOf(SettingsCall.AddDevice), settings.calls)
            },
        )
    }

    @Test
    fun inviteSomeoneOpensTheInviteForm() {
        openMenu()
        perform(
            Interaction.OPEN_INVITE_FROM_MENU,
            action = { compose.onNodeWithText("Invite someone").performClick() },
            shows = {
                compose.onNodeWithText("Invite a person").assertIsDisplayed()
                compose.onNodeWithText("Create invite").assertIsDisplayed()
            },
        )
    }
}
