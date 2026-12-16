package fm.bae.app.core

import android.app.Activity
import android.content.Intent
import android.net.Uri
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
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeHistorySharing
import java.io.File

/** Each interaction with People and devices and its dialogs, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class MembersInteractionTest : SettingsInteraction() {
    @Test
    fun theNameRowRenamesThePerson() {
        compose.openPeople()

        val counter =
            compose.counting {
                compose.clickText("Name")
                compose.replaceFieldText("Renamed Person")
                compose.clickText("Save")
                compose.waitUntilShows(hasText("Renamed Person"))
            }

        compose.onNodeWithText("Renamed Person").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.ProfileName("Renamed Person")), settings.calls)
        assertWithinBudget(Interaction.RENAME_PERSON, counter)
    }

    @Test
    fun thePictureRowSetsThePickedPicture() {
        compose.openPeople()

        val picked = pickedPicture()
        val counter = compose.counting { pickPicture(picked) }

        compose.onNodeWithText("Remove picture").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.Avatar(picked.readBytes().toList())), settings.calls)
        assertWithinBudget(Interaction.SET_PICTURE, counter)
    }

    @Test
    fun removePictureClearsThePicture() {
        compose.openPeople()
        pickPicture(pickedPicture())

        val counter =
            compose.counting {
                compose.clickText("Remove picture")
                compose.waitUntilGone(hasText("Remove picture"))
            }

        compose.onNodeWithText("Remove picture").assertDoesNotExist()
        assertEquals(SettingsCall.Avatar(null), settings.calls.last())
        assertWithinBudget(Interaction.REMOVE_PICTURE, counter)
    }

    private fun pickedPicture(): File {
        val file = File(compose.activity.cacheDir, "picked.jpg")
        checkNotNull(javaClass.classLoader?.getResourceAsStream("Copper Sky.jpg")) { "the test has no artwork" }
            .use { bytes -> file.outputStream().use(bytes::copyTo) }
        return file
    }

    /** Taps Picture and answers the photo picker it opens with a picture file, until the picture is the person's. */
    private fun pickPicture(file: File) {
        compose.clickText("Picture")
        compose.runOnUiThread {
            val activity = shadowOf(compose.activity)
            activity.receiveResult(
                activity.nextStartedActivityForResult.intent,
                Activity.RESULT_OK,
                Intent().setData(Uri.fromFile(file)),
            )
        }
        compose.waitUntilShows(hasText("Remove picture"))
    }

    @Test
    fun theListeningHistoryRowOffersWhoSeesPlaysAndShowsTheOnePicked() {
        compose.openPeople()

        val counter =
            compose.counting {
                compose.clickText("Listening history")
                compose.clickText("Everyone")
                compose.waitUntilShows(hasText("Everyone"))
            }

        compose.onNodeWithText("Everyone").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.HistorySharing(BridgeHistorySharing.HOUSEHOLD)), settings.calls)
        assertWithinBudget(Interaction.SET_LISTENING_HISTORY, counter)
    }

    @Test
    fun theDevicesRowOpensThePersonsDevices() {
        compose.openPeople()

        val counter = compose.counting { compose.clickText("Devices") }

        compose.onNodeWithText("Your devices").assertIsDisplayed()
        compose.onNodeWithText("This device").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_DEVICES, counter)
    }

    @Test
    fun theAddDeviceRowShowsTheCodeToScan() {
        compose.openPeople()
        compose.clickText("Devices")

        val counter =
            compose.counting {
                compose.clickText("Add device")
                compose.waitForText("Scan or enter the code on the new device.")
            }

        compose.onNodeWithText("Add a device").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.AddDevice), settings.calls)
        assertWithinBudget(Interaction.ADD_DEVICE, counter)
    }

    @Test
    fun doneClosesTheAddDeviceDialog() {
        compose.openPeople()
        compose.clickText("Devices")
        compose.clickText("Add device")
        compose.waitForText("Scan or enter the code on the new device.")

        val counter = compose.counting { compose.clickText("Done") }

        compose.onNodeWithText("Add a device").assertDoesNotExist()
        assertEquals(listOf(SettingsCall.AddDevice, SettingsCall.EndPairing(SettingsLibrary.PAIRING_ID)), settings.calls)
        assertWithinBudget(Interaction.CLOSE_ADD_DEVICE, counter)
    }

    @Test
    fun theInviteRowOpensTheInviteForm() {
        compose.openPeople()

        val counter = compose.counting { compose.clickText("Invite") }

        compose.onNodeWithText("Invite a person").assertIsDisplayed()
        compose.onNodeWithText("Create invite").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_INVITE, counter)
    }
}
