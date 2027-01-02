package fm.bae.app.core

import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.deviceName
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.OpenPrepared
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Tapping a saved restore code with an S3 key opens its library. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SavedCodeFakeApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeRestoredTest : WelcomeInteraction() {
    @Test
    fun theLibraryOpensAgain() {
        settleLaunch()

        perform(Interaction.RESTORE_SAVED_CODE, { compose.savedCodeRow().performClick() }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(
                listOf(
                    StartApp,
                    ListLibraries,
                    WelcomeCall.ListSavedCodes,
                    WelcomeCall.RestoreSaved(CODE_LIBRARY_ID, null, deviceName(compose.activity)),
                    OpenPrepared(CODE_LIBRARY_ID, true),
                    ListLibraries,
                ),
                device.calls,
            )
        }
    }
}
