package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.deviceName
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_shared.BridgeSyncResetCause
import uniffi.bae_bridge_shared.BridgeSyncTone

/**
 * A failed close of the open library still reaches the screen the close came before, which shows core's line for
 * the failure.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsLifecycleFakeApp::class, qualifiers = "w411dp-h914dp")
class FailedCloseInteractionTest : LifecycleInteraction() {
    @Test
    fun leavingTheLibraryReachesTheWelcome() {
        openLibrary()
        compose.openLibraries()
        failTheNextClose()

        perform(Interaction.FAIL_TO_CLOSE_LEFT_LIBRARY, { compose.chooseRemoveOnOpenLibrary() }) {
            compose.onNodeWithText(REMOVE_ASK, substring = true).assertIsDisplayed()
            compose.requireShown(CLOSE_FAILURE)
            assertEquals(listOf(LifecycleCall.Close(SettingsLibrary.ID)), device.calls.filterIsInstance<LifecycleCall.Close>())
        }
    }

    @Test
    fun enteringARestoreCodeReachesTheRestore() {
        openSyncOffering(BridgeSyncFix.EnterRestoreCode(BridgeMessage("core.sync.restore_device.warning", emptyList())))
        failTheNextClose()

        perform(Interaction.FAIL_TO_CLOSE_BEFORE_RESTORE, { compose.clickText("Enter restore code…") }) {
            compose.requireShown("Restore this library")
            compose.requireShown(CLOSE_FAILURE)
            assertEquals(listOf(LifecycleCall.Close(SettingsLibrary.ID)), device.calls.filterIsInstance<LifecycleCall.Close>())
        }
    }

    @Test
    fun resettingFromTheCloudReachesTheResetLibrary() {
        openSyncOffering(
            BridgeSyncFix.ResetDevice(
                BridgeSyncResetCause.REPLACED,
                BridgeStoredAt.Cloud,
                BridgeMessage("core.sync.reset_from_cloud", emptyList()),
            ),
        )
        compose.clickText("Reset from cloud…")
        failTheNextClose()

        perform(Interaction.FAIL_TO_CLOSE_BEFORE_RESET, { compose.clickText("Reset") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            compose.requireShown(CLOSE_FAILURE)
            assertEquals(listOf(LifecycleCall.Close(SettingsLibrary.ID)), device.calls.filterIsInstance<LifecycleCall.Close>())
            assertEquals(
                listOf(LifecycleCall.Reset(SettingsLibrary.ID, deviceName(compose.activity))),
                device.calls.filterIsInstance<LifecycleCall.Reset>(),
            )
        }
    }

    /** Opens the library's Sync page, whose status offers [fix]. */
    private fun openSyncOffering(fix: BridgeSyncFix) {
        openLibrary()
        compose.openLibrarySettings()
        compose.clickText("Sync")
        val status =
            BridgeFixtures.syncStatus("core.sync.status.signed_out_s3", BridgeSyncTone.WARNING)
        handle.syncStatus.deliver(status.copy(shown = status.shown.copy(fix = fix)))
        compose.waitForIdle()
    }

    /** Fails the next close of a library, and no later one. */
    private fun failTheNextClose() {
        // The close runs off the main thread, which can't reach the app through the compose rule.
        val lifecycle = device
        lifecycle.onClose = {
            lifecycle.onClose = {}
            throw BridgeException.Diagnostic(BridgeErrorCategory.Database, "the close failed")
        }
    }

    private companion object {
        /** Core's line for the failure, which differs from the line a reported bug shows. */
        const val CLOSE_FAILURE = "Something went wrong reading your library."
    }
}

/** The app over the settings library, whose closes a test fails. */
class SettingsLifecycleFakeApp : LifecycleFakeApp() {
    override val core: FakeCoreState get() = SettingsLibrary.device()
}
