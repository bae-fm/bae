package fm.bae.app.core

import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasProgressBarRangeInfo
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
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

        answers.hold("forgetSavedRestoreCode")
        perform(
            Interaction.DELETE_SAVED_CODE,
            action = {
                compose.clickText("Delete")
                compose.onNodeWithContentDescription("More").assertIsDisplayed().assertIsNotEnabled()
                compose.onNode(hasProgressBarRangeInfo(ProgressBarRangeInfo.Indeterminate)).assertDoesNotExist()
                assertTrue(answers.handOnHeld("forgetSavedRestoreCode"))
            },
            shows = {
                compose.onAllNodesWithText(SAVED_CODES_LISTED).assertCountEquals(0)
                assertEquals(
                    listOf(
                        StartApp,
                        ListLibraries,
                        WelcomeCall.ListSavedCodes,
                        WelcomeCall.ForgetSaved(CODE_LIBRARY_ID),
                        WelcomeCall.ListSavedCodes,
                    ),
                    device.calls,
                )
            },
        )
    }
}
