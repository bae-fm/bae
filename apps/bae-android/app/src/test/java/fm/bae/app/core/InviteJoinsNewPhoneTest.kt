package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.deviceName
import fm.bae.app.fakecore.JoinOutcome
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person joins through an invite and the library opens after approval. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class InviteJoinsNewPhoneTest : WelcomeInteraction() {
    @Test
    fun theLibraryOpensOnceTheOtherDeviceApproves() {
        settleLaunch()
        compose.typeCode(INVITE_CODE)
        val findJoin = WelcomeCall.FindJoin(CODE_LIBRARY_ID)

        perform(Interaction.ENTER_INVITE, { compose.clickText("Continue") }) {
            compose.requireShown("You are invited to $INVITED_LIBRARY")
            assertEquals(listOf(findJoin), device.calls)
        }

        compose.typeJoinName()
        val join = WelcomeCall.Join(INVITE_CODE, JOINER, deviceName(compose.activity))
        perform(Interaction.JOIN_WITH_INVITE, { compose.clickText("Join") }) {
            compose.requireShown("Waiting for $INVITER to let you in…")
            assertEquals(listOf(findJoin, join), device.calls)
        }

        device.finishJoin(JoinOutcome.APPROVED)
        compose.requireShown("No albums yet")
        compose.openLibraries()
        compose.requireShown(INVITED_LIBRARY)
    }
}
