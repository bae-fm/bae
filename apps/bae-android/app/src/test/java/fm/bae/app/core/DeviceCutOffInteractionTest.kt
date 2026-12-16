package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeDeviceCutOff
import uniffi.bae_bridge_settings.BridgeDeviceRemoval
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeProviderSignOut
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeStorageLocation

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = CutOffFakeApp::class, qualifiers = "w411dp-h914dp")
class DeviceCutOffInteractionTest : SettingsInteraction() {
    @Test
    fun notYetClosesTheProviderStep() {
        openOwnProviderStep()

        val counter = compose.counting { compose.clickText("Not yet") }

        compose.onNodeWithText(PROVIDER_STEP).assertDoesNotExist()
        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertEquals(listOf(SettingsCall.RemoveDevice(LAPTOP_ID)), settings.calls)
        assertWithinBudget(Interaction.PUT_OFF_CUT_OFF, counter)
    }

    @Test
    fun confirmingCutsTheDeviceOff() {
        openOwnProviderStep()
        settings.finishDeviceRemoval(LAPTOP_ID)
        compose.waitForIdle()

        val counter = compose.counting { compose.clickText("I cut off this device") }

        compose.onNodeWithText(PROVIDER_STEP).assertDoesNotExist()
        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertEquals(listOf(SettingsCall.RemoveDevice(LAPTOP_ID), SettingsCall.ConfirmCutOff(LAPTOP_ID)), settings.calls)
        assertWithinBudget(Interaction.CONFIRM_CUT_OFF, counter)
    }

    @Test
    fun confirmingBeforeTheRemovalSyncsAsksToRetry() {
        openOwnProviderStep()
        settings.cutOffOutcome = BridgeDeviceCutOff.DEVICE_NOT_GONE

        val counter = compose.counting { compose.clickText("I cut off this device") }

        compose.onNodeWithText(RETRY_TITLE).assertIsDisplayed()
        compose.onNodeWithText("Try again after the next sync.").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.RemoveDevice(LAPTOP_ID), SettingsCall.ConfirmCutOff(LAPTOP_ID)), settings.calls)
        assertWithinBudget(Interaction.CONFIRM_CUT_OFF_TOO_EARLY, counter)
    }

    @Test
    fun retryAfterTheRemovalSyncsCutsTheDeviceOff() {
        openRetry()
        settings.finishDeviceRemoval(LAPTOP_ID)
        settings.cutOffOutcome = BridgeDeviceCutOff.CONFIRMED
        compose.waitForIdle()

        val counter = compose.counting { compose.clickText("Retry") }

        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertEquals(
            listOf(SettingsCall.RemoveDevice(LAPTOP_ID), SettingsCall.ConfirmCutOff(LAPTOP_ID), SettingsCall.ConfirmCutOff(LAPTOP_ID)),
            settings.calls,
        )
        assertWithinBudget(Interaction.RETRY_CUT_OFF, counter)
    }

    @Test
    fun notYetClosesTheRetry() {
        openRetry()

        val counter = compose.counting { compose.clickText("Not yet") }

        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertEquals(listOf(SettingsCall.RemoveDevice(LAPTOP_ID), SettingsCall.ConfirmCutOff(LAPTOP_ID)), settings.calls)
        assertWithinBudget(Interaction.PUT_OFF_CUT_OFF_RETRY, counter)
    }

    @Test
    fun closeClosesTheProviderStepOfAnotherPersonsDevice() {
        settings.giveMember(otherMember(access = BridgeMemberAccess.ProviderAccount("member@example.test")))
        compose.openPeople()
        compose.clickText(OTHER_PERSON)
        openProviderStep(offersCutOff = false)
        compose.onNodeWithText("I cut off this device").assertDoesNotExist()

        val counter = compose.counting { compose.clickText("Close") }

        compose.onNodeWithText(PROVIDER_STEP).assertDoesNotExist()
        assertEquals(listOf(SettingsCall.RemoveDevice(OTHER_DEVICE_ID)), settings.calls)
        assertWithinBudget(Interaction.CLOSE_PROVIDER_STEP, counter)
    }

    private fun openOwnProviderStep() {
        compose.openOwnDevices()
        openProviderStep(offersCutOff = true)
    }

    private fun openProviderStep(offersCutOff: Boolean) {
        settings.deviceRemoval =
            BridgeDeviceRemoval(BridgeProviderSignOut.RemoveAppAccess(BridgeCloudProvider.DROPBOX), offersCutOff)
        compose.chooseDeviceRemoval()
        compose.clickText("Remove")
        compose.onNodeWithText(PROVIDER_STEP).assertIsDisplayed()
    }

    private fun openRetry() {
        openOwnProviderStep()
        settings.cutOffOutcome = BridgeDeviceCutOff.DEVICE_NOT_GONE
        compose.clickText("I cut off this device")
        compose.onNodeWithText(RETRY_TITLE).assertIsDisplayed()
    }

    private companion object {
        const val PROVIDER_STEP = "Remove bae’s access in the provider’s account settings."
        const val RETRY_TITLE = "The removal has not reached this device yet"
    }
}

class CutOffFakeApp : FakeCoreTestApp() {
    override val core
        get() =
            SettingsLibrary.device(
                BridgeRecordedStorage(
                    location =
                        BridgeStorageLocation.Dropbox(
                            BridgeDropboxLocation.AppFolder,
                            accountLabel = "owner@example.test",
                            folderLabel = null,
                        ),
                    access = BridgeMemberAccess.ProviderAccount("owner@example.test"),
                ),
            )
}
