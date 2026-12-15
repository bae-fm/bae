package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person taps a saved restore code that has its S3 key saved beside it, and the phone restores the library and opens it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeRestoredTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryOpensAgain() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachSavedCode()

        val counter =
            compose.counting {
                compose.savedCodeRow().performClick()
                compose.waitUntilShown(TWELVE_DISC_ALBUM)
            }

        compose.requireShown(TWELVE_DISC_ALBUM)
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.RESTORE_SAVED_CODE, counter))
    }
}
