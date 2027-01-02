package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Delete… on a saved restore code asks for confirmation. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SavedCodeFakeApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeDeleteAskedTest : WelcomeInteraction() {
    @Test
    fun theWelcomeAsksBeforeDeleting() {
        settleLaunch()
        compose.requireShown(SAVED_CODES_LISTED)

        perform(Interaction.DELETE_SAVED_CODE_ASKED, { compose.chooseDeleteSavedCode() }) {
            compose.requireShown("Delete this restore code?")
            compose
                .onNode(
                    hasText("from this device only. It does not delete the library, or anything in the cloud.", substring = true),
                ).assertIsDisplayed()
            assertEquals(listOf(StartApp, ListLibraries, WelcomeCall.ListSavedCodes), device.calls)
        }
    }
}
