package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.After
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import java.io.File

/**
 * Each interaction with the screen for a removal's remaining files: the person removes a library from the welcome,
 * it leaves its store, and core can't delete bae's own files for it.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class RemovalIncompleteInteractionTest : InteractionOnCore() {
    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    private var allowDeletion: () -> Unit = {}

    @After
    fun allowDeleting() = allowDeletion()

    @Test
    fun retryDeletesTheFilesAndOpensTheOtherLibrary() {
        openLibrary()
        val id = app.secondStoreDirectory().name
        compose.reachWelcome()
        compose.waitThrough(LIBRARIES_LISTED)
        allowDeletion = stopDeletion(File(app.filesDir, ".bae/libraries/$id"))
        compose.chooseOnOtherLibrary("Remove…")
        compose.waitThrough("Remove")
        compose.clickText("Remove")
        compose.waitThrough("Retry")
        allowDeleting()

        perform(
            Interaction.RETRY_REMAINING_FILES,
            {
                compose.onNodeWithText("Retry").performClick()
                compose.waitThrough(TWELVE_DISC_ALBUM)
                compose.awaitSync()
            },
        ) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }
}
