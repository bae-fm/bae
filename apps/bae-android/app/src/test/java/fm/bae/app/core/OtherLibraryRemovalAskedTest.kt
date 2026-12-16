package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Removing another library asks for confirmation. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class OtherLibraryRemovalAskedTest : LifecycleInteraction() {
    @Test
    fun theConfirmationNamesTheLibrary() {
        openLibrary()
        compose.openLibraries()
        val before = device.calls.size

        perform(Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, { compose.chooseOnOtherLibrary("Remove…") }) {
            compose.onNode(hasText(REMOVE_ASK, substring = true) and hasText(SECOND_LIBRARY, substring = true)).assertIsDisplayed()
            compose.requireShown("Cancel")
            assertEquals(listOf(LifecycleCall.UnsentBeforeRemoval(SECOND_LIBRARY_ID)), device.calls.drop(before))
        }
    }
}
