package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.deviceName
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.shots.KeptLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeMessageArg
import uniffi.bae_bridge_shared.BridgeStorageFailure
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_sync.BridgeCopyReset
import uniffi.bae_bridge_sync.BridgeCopyResetNotice

/** A reset or a restore of a library that a computer keeps names the computer once the library is closed. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = KeptLibraryFakeApp::class, qualifiers = "w411dp-h914dp")
class ResetFromComputerTest : LifecycleInteraction() {
    @Test
    fun aFailedResetAndItsNoticeNameTheComputer() {
        openLibrary()
        device.resetFailure =
            BridgeException.Diagnostic(BridgeErrorCategory.Storage(BridgeStorageFailure.File), "could not replace library files")
        val intro = BridgeMessage("core.sync.copy_reset.notice_from_computer", listOf(BridgeMessageArg("computer", KeptLibrary.COMPUTER)))
        handle.sync().copyBehind.complete(
            BridgeCopyReset(BridgeStoredAt.Computer(KeptLibrary.COMPUTER), BridgeCopyResetNotice(intro, emptyList())),
        )
        compose.waitForIdle()
        compose.requireShown("Could not reset from Ana’s Mac")

        device.resetFailure = null
        perform(Interaction.RETRY_RESET, { compose.clickText("Retry") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            compose.requireShown(
                "Another installation of this device had newer changes, so bae reset this device’s copy from Ana’s Mac.",
            )
            assertEquals(
                List(2) { LifecycleCall.Reset(SettingsLibrary.ID, deviceName(compose.activity)) },
                device.calls.filterIsInstance<LifecycleCall.Reset>(),
            )
        }
    }

    @Test
    fun theRestoreSaysThatItLoadsTheLibraryFromTheComputer() {
        openLibrary()
        compose.openLibrarySettings()
        compose.clickText("Sync")
        val status = BridgeFixtures.syncStatus("core.sync.synced", BridgeSyncTone.WARNING)
        val warning =
            BridgeMessage(
                "core.sync.restore_device.warning_from_computer",
                listOf(BridgeMessageArg("computer", KeptLibrary.COMPUTER)),
            )
        handle.syncStatus.deliver(status.copy(shown = status.shown.copy(fix = BridgeSyncFix.EnterRestoreCode(warning))))
        compose.waitForIdle()
        compose.clickText("Enter restore code…")

        compose.requireShown(
            "Restoring loads the library from Ana’s Mac again with your current restore code, and discards edits on " +
                "this device that have not synced.",
        )
    }
}

/** The app over the settings library, which Ana’s Mac keeps. */
class KeptLibraryFakeApp : LifecycleFakeApp() {
    override val core: FakeCoreState
        get() =
            SettingsLibrary.device(
                BridgeRecordedStorage(KeptLibrary.storage, BridgeMemberAccess.S3AccessKey(SettingsLibrary.ACCESS_KEY)),
            )
}
