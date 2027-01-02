package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.deviceName
import fm.bae.app.fakecore.JoinOutcome
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** OK on the ended invite returns to the welcome's code buttons. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class JoinEndedAcknowledgedTest : WelcomeInteraction() {
    @Test
    fun theWelcomeShowsItsCodeButtons() {
        settleLaunch()
        compose.reachJoinName()
        compose.typeJoinName()
        compose.clickText("Join")
        compose.requireShown("Waiting for $INVITER to let you in…")
        device.finishJoin(JoinOutcome.DECLINED)
        compose.requireShown("This invite has ended")

        perform(Interaction.ACKNOWLEDGE_ENDED_JOIN, { compose.clickText("OK") }) {
            compose.requireShown("Scan code")
            compose.requireShown("Enter code")
            assertEquals(
                listOf(
                    StartApp,
                    ListLibraries,
                    WelcomeCall.ListSavedCodes,
                    WelcomeCall.FindJoin(CODE_LIBRARY_ID),
                    WelcomeCall.Join(INVITE_CODE, JOINER, deviceName(compose.activity)),
                    WelcomeCall.SetJoinScreenShown(true),
                    WelcomeCall.ListSavedCodes,
                ),
                device.calls,
            )
        }
    }
}
