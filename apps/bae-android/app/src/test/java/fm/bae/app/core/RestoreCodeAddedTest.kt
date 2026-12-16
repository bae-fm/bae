package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.deviceName
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.OpenPrepared
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Add opens the library after the person enters the restore code's S3 key. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class RestoreCodeAddedTest : WelcomeInteraction() {
    @Test
    fun theLibraryOpensOnThisPhone() {
        settleLaunch()
        compose.reachS3KeyDialog()
        compose.typeS3Key()
        val before = device.calls.size

        perform(Interaction.ADD_DEVICE_WITH_RESTORE_CODE, { compose.clickText("Add") }) {
            compose.requireShown("No albums yet")
            assertEquals(
                listOf(
                    WelcomeCall.Restore(RESTORE_CODE, RESTORE_CREDENTIALS, deviceName(compose.activity)),
                    OpenPrepared(CODE_LIBRARY_ID, true),
                    ListLibraries,
                ),
                device.calls.drop(before),
            )
            compose.openLibraries()
            compose.requireShown(INVITED_LIBRARY)
        }
    }
}
