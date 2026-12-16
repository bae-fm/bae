package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The welcome checks for unsent changes before removing a library. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LifecycleFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryRemovalConfirmedTest : LifecycleInteraction() {
    @Test
    fun welcomeWarnsAboutUnsentChangesAndRemovesTheLibraryAfterConfirmation() {
        openLibrary()
        compose.reachWelcome()
        device.librariesWithUnsentChanges = setOf(RUN_LIBRARY_ID)
        answers.hold("unsentBeforeRemoval")
        answers.hold("removeClosedLibrary")
        compose.onNodeWithContentDescription("More").performClick()
        val before = device.calls.size
        val question = "Remove $RUN_LIBRARY from this device?"

        perform(
            Interaction.ASK_TO_REMOVE_WELCOME_LIBRARY,
            action = {
                compose.clickText("Remove…")
                compose.onNodeWithText("Opening the library…").assertExists()
                compose.onNodeWithContentDescription("More").assertDoesNotExist()
                compose.onNodeWithText(question).assertDoesNotExist()
                assertTrue(answers.handOnHeld("unsentBeforeRemoval"))
            },
        ) {
            compose.onNodeWithText(question).assertExists()
            compose.onNodeWithText("Unsent changes will be lost").assertExists()
            compose.onNodeWithText("The library will remain in the cloud and on your other devices.").assertExists()
            assertEquals(listOf(LifecycleCall.UnsentBeforeRemoval(RUN_LIBRARY_ID)), device.calls.drop(before))
        }

        perform(
            Interaction.CONFIRM_LIBRARY_REMOVAL,
            action = {
                compose.clickText("Remove")
                compose.onNodeWithText(RUN_LIBRARY).assertExists()
                compose.onNodeWithContentDescription("More").assertDoesNotExist()
                assertTrue(answers.handOnHeld("removeClosedLibrary"))
            },
        ) {
            compose.onNodeWithText(RUN_LIBRARY).assertDoesNotExist()
            compose.onNodeWithText("Enter code").assertExists()
            assertEquals(
                listOf(
                    LifecycleCall.UnsentBeforeRemoval(RUN_LIBRARY_ID),
                    LifecycleCall.Open(RUN_LIBRARY_ID, false),
                    LifecycleCall.Remove(RUN_LIBRARY_ID),
                    ListLibraries,
                ),
                device.calls.drop(before),
            )
        }
    }
}
