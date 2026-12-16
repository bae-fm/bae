package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Back from Libraries shows the open library again. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class LibrariesLeftTest : LifecycleInteraction() {
    @Test
    fun theLibraryScreenShowsAgain() {
        openLibrary()
        compose.openLibraries()
        val before = device.calls

        perform(Interaction.BACK_FROM_LIBRARIES, { compose.onNodeWithContentDescription("Back to library").performClick() }) {
            compose.onNodeWithContentDescription("More options").assertIsDisplayed()
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(before, device.calls)
        }
    }
}
