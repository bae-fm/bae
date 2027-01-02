package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Entering an unreadable code shows the welcome's error. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class UnreadableCodeEnteredTest : WelcomeInteraction() {
    @Test
    fun theWelcomeSaysTheCodeIsUnreadable() {
        settleLaunch()
        compose.typeCode("not a code")

        perform(Interaction.ENTER_UNREADABLE_CODE, { compose.clickText("Continue") }) {
            compose.requireShown("This is not a restore code or an invite.")
            assertEquals(listOf(StartApp, ListLibraries, WelcomeCall.ListSavedCodes), device.calls)
        }
    }
}
