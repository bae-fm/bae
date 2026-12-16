package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person confirms removing the library they left. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LifecycleFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryRemovalConfirmedTest : LifecycleInteraction() {
    @Test
    fun theLibraryLeavesTheDevice() {
        openLibrary()
        compose.openLibraries()
        compose.chooseRemoveOnOpenLibrary()
        compose.waitForIdle()

        perform(Interaction.CONFIRM_LIBRARY_REMOVAL, { compose.clickText("Remove") }) {
            compose.onAllNodesWithText(LIBRARIES_LISTED).assertCountEquals(0)
            compose.requireShown("Enter code")
            assertEquals(listOf(LifecycleCall.Remove(RUN_LIBRARY_ID)), device.calls.filterIsInstance<LifecycleCall.Remove>())
        }
    }
}
