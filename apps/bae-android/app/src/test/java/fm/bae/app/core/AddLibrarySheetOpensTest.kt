package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person taps Add library on the welcome that lists a library, and a sheet offers Scan code and Enter code. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AddLibrarySheetOpensTest : InteractionOnFake() {
    @Test
    fun theSheetOffersScanAndEnterCode() {
        openLibrary()
        compose.reachWelcome()

        perform(
            Interaction.OPEN_ADD_LIBRARY,
            action = { compose.onNodeWithText("Add library").performClick() },
            shows = {
                compose.requireShown("Scan code")
                compose.requireShown("Enter code")
            },
        )
    }
}
