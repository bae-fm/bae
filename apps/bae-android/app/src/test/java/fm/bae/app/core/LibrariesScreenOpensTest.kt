package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Libraries lists the libraries the device reported when the app opened. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class LibrariesScreenOpensTest : LifecycleInteraction() {
    @Test
    fun theScreenListsTheDevicesLibraries() {
        openLibrary()
        compose.onNodeWithContentDescription("More options").performClick()
        compose.waitForIdle()
        val before = device.calls

        perform(Interaction.OPEN_LIBRARIES, { compose.clickText("Libraries") }) {
            compose.requireShown("Libraries")
            compose.requireShown(RUN_LIBRARY)
            compose.requireShown(SECOND_LIBRARY)
            assertEquals(before, device.calls)
        }
    }
}
