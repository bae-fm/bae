package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Confirming deletion removes the saved restore code from the welcome. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SavedCodeFakeApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeDeletedTest : WelcomeInteraction() {
    @Test
    fun theCodeLeavesTheList() {
        settleLaunch()
        compose.chooseDeleteSavedCode()

        perform(Interaction.DELETE_SAVED_CODE, { compose.clickText("Delete") }) {
            compose.onAllNodesWithText(SAVED_CODES_LISTED).assertCountEquals(0)
            assertEquals(
                listOf(WelcomeCall.ListSavedCodes, WelcomeCall.ForgetSaved(CODE_LIBRARY_ID), WelcomeCall.ListSavedCodes),
                device.calls,
            )
        }
    }
}
