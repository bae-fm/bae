package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Back from the join name form returns to the welcome's code buttons. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class JoinNameLeftTest : WelcomeInteraction() {
    @Test
    fun theWelcomeShowsItsCodeButtons() {
        settleLaunch()
        compose.reachJoinName()

        perform(Interaction.LEAVE_JOIN_NAME, { compose.onNodeWithContentDescription("Back").performClick() }) {
            compose.requireShown("Scan code")
            compose.requireShown("Enter code")
            assertEquals(
                listOf(
                    StartApp,
                    ListLibraries,
                    WelcomeCall.ListSavedCodes,
                    WelcomeCall.FindJoin(CODE_LIBRARY_ID),
                    WelcomeCall.ListSavedCodes,
                ),
                device.calls,
            )
        }
    }
}
