package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Cancel keeps the saved restore code on the welcome. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SavedCodeFakeApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeDeleteCancelledTest : WelcomeInteraction() {
    @Test
    fun theCodeStaysListed() {
        settleLaunch()
        compose.chooseDeleteSavedCode()

        perform(Interaction.CANCEL_SAVED_CODE_DELETE, { compose.clickText("Cancel") }) {
            compose.requireShown(SAVED_CODES_LISTED)
            compose.requireShown(RUN_LIBRARY)
            assertEquals(listOf(StartApp, ListLibraries, WelcomeCall.ListSavedCodes), device.calls)
        }
    }
}
