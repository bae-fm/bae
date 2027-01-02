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

/** Enter code opens the welcome's code dialog. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class CodeEntryOpensTest : WelcomeInteraction() {
    @Test
    fun theDialogTakesTheCode() {
        settleLaunch()

        perform(Interaction.OPEN_CODE_ENTRY, { compose.clickText("Enter code") }) {
            compose.requireShown("Restore code or invite")
            assertEquals(listOf(StartApp, ListLibraries, WelcomeCall.ListSavedCodes), device.calls)
        }
    }
}
