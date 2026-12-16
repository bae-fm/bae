package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.deviceName
import fm.bae.app.fakecore.OpenPrepared
import fm.bae.app.fakecore.ResumeReplacement
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeReplacedBy

/** The person can leave an unfinished restore waiting or finish it with a restore code. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = UnfinishedRestoreFakeApp::class, qualifiers = "w411dp-h914dp")
class UnfinishedRestoreInteractionTest : WelcomeInteraction() {
    private val resume = ResumeReplacement(CODE_LIBRARY_ID, BridgeReplacedBy.RESTORE)

    private fun reachRestoreUnfinished() {
        settleLaunch()
        compose.requireShown("Finish restoring this library")
        compose.requireShown("Details")
        assertEquals(listOf(WelcomeCall.ListLibraries, resume), device.calls)
    }

    @Test
    fun backLeavesTheRestoreWaiting() {
        reachRestoreUnfinished()

        perform(Interaction.LEAVE_RESTORE_UNFINISHED, ::goBack) {
            compose.requireShown(LIBRARIES_LISTED)
            compose.requireShown(RUN_LIBRARY)
            // The welcome first shows its empty layout, then its list once the installed library arrives.
            assertEquals(
                listOf(
                    WelcomeCall.ListLibraries,
                    resume,
                    WelcomeCall.ListLibraries,
                    WelcomeCall.ListSavedCodes,
                    WelcomeCall.ListSavedCodes,
                ),
                device.calls,
            )
        }
    }

    @Test
    fun restoreCodeFinishesTheRestore() {
        reachRestoreUnfinished()
        compose.reachS3KeyDialog()
        compose.typeS3Key()

        perform(Interaction.FINISH_RESTORE_WITH_CODE, { compose.clickText("Restore") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(
                listOf(
                    WelcomeCall.ListLibraries,
                    resume,
                    WelcomeCall.Replace(CODE_LIBRARY_ID, RESTORE_CODE, RESTORE_CREDENTIALS, deviceName(compose.activity)),
                    OpenPrepared(CODE_LIBRARY_ID, true),
                    WelcomeCall.ListLibraries,
                ),
                device.calls,
            )
        }
    }
}
