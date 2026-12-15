package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule

/**
 * An interaction test of the app's own activity over the run's library: [openLibrary] waits for the library's grid, and
 * [perform] does one interaction, waits until the app has settled, checks what the screen shows, and checks the
 * work the interaction took against its budget.
 */
abstract class InteractionOnCore {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    /** Waits until the app has opened its library and shows the run fixture's album. */
    protected fun openLibrary() {
        compose.startOnTheLibrary()
    }

    /** From the library, opens the person's menu and chooses [item], and waits until the app has settled. */
    protected fun chooseFromPersonMenu(item: String) {
        compose.onNodeWithContentDescription("Your menu").performClick()
        compose.clickText(item)
    }

    /** The person's back gesture, once the app has settled. */
    protected fun goBack() {
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
    }

    /**
     * Does [interaction] by running [action], waits until the app has settled, runs [shows] to check what the screen
     * shows, then fails when a composable or View did more work than [interaction]'s budget.
     */
    protected fun perform(
        interaction: Interaction,
        action: () -> Unit,
        shows: () -> Unit,
    ) {
        val counter = compose.counting(action)
        shows()
        assertWithinBudget(interaction, counter)
    }
}
