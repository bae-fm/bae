package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Removing the open library closes it and asks for confirmation on the welcome. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LifecycleFakeApp::class, qualifiers = "w411dp-h914dp")
class OpenLibraryLeftTest : LifecycleInteraction() {
    @Test
    fun theWelcomeAsksToRemoveTheLibrary() {
        openLibrary()
        compose.openLibraries()

        perform(Interaction.LEAVE_OPEN_LIBRARY, { compose.chooseRemoveOnOpenLibrary() }) {
            compose.onNode(hasText(REMOVE_ASK, substring = true)).assertIsDisplayed()
            compose.requireShown("Cancel")
            assertEquals(listOf(LifecycleCall.Close(RUN_LIBRARY_ID)), device.calls.filterIsInstance<LifecycleCall.Close>())
            assertEquals(emptyList<LifecycleCall.Remove>(), device.calls.filterIsInstance<LifecycleCall.Remove>())
        }
    }
}
