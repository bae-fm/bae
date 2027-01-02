package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.deviceName
import fm.bae.app.fakecore.JoinOutcome
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.OpenPrepared
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person joins through an invite and the library opens after approval. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class InviteJoinsNewPhoneTest : WelcomeInteraction() {
    @Test
    fun theInviteShowsTheNameForm() {
        settleLaunch()
        compose.typeCode(INVITE_CODE)
        val findJoin = WelcomeCall.FindJoin(CODE_LIBRARY_ID)

        perform(Interaction.ENTER_INVITE, { compose.clickText("Continue") }) {
            compose.requireShown("You are invited to $INVITED_LIBRARY")
            assertEquals(listOf(StartApp, ListLibraries, WelcomeCall.ListSavedCodes, findJoin), device.calls)
        }
    }

    @Test
    fun theLibraryOpensOnceTheOtherDeviceApproves() {
        settleLaunch()
        compose.reachJoinName()
        compose.typeJoinName()
        val before = device.calls.size
        val join = WelcomeCall.Join(INVITE_CODE, JOINER, deviceName(compose.activity))
        perform(Interaction.JOIN_WITH_INVITE, { compose.clickText("Join") }) {
            compose.requireShown("Waiting for $INVITER to let you in…")
            assertEquals(listOf(join, WelcomeCall.SetJoinScreenShown(true)), device.calls.drop(before))
        }

        device.finishJoin(JoinOutcome.APPROVED)
        compose.requireShown("No albums yet")
        assertEquals(listOf(OpenPrepared(CODE_LIBRARY_ID, true)), device.calls.filterIsInstance<OpenPrepared>())
        assertFalse(device.calls.contains(WelcomeCall.CancelJoin))
        compose.openLibraries()
        compose.requireShown(INVITED_LIBRARY)
    }
}
