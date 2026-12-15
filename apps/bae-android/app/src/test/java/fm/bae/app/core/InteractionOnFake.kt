package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.FakeAnswered
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.ui.work.Interaction
import org.junit.Rule

/**
 * An interaction test of the app's own activity over a fake core ([FakeCoreTestApp]): [openLibrary] has the app open
 * its library and waits for the library's grid, and [perform] does one interaction, waits until the app has settled,
 * checks what the screen shows, and checks the work the interaction took against its budget.
 */
abstract class InteractionOnFake {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val app get() = compose.activity.application as FakeCoreTestApp

    /** The open library's fake handle: its state a test changes, and the calls the app made to it. */
    internal val handle: FakeAppHandle get() = checkNotNull(app.openedHandle) { "the app has opened no library" }

    /**
     * Has the app open its library, which takes the fake's answers one at a time, and waits until the app shows [album],
     * by default the run fixture's.
     */
    protected fun openLibrary(album: String = TWELVE_DISC_ALBUM) {
        compose.registerIdlingResource(FakeAnswered(app.answerLine, checkNotNull(app.coreWaits)))
        compose.waitForIdle()
        compose.onNodeWithText(album).assertExists()
    }

    /** Opens the album titled [title], by default the run fixture's, from its card in the library, and waits for the app to settle. */
    protected fun openAlbum(title: String = TWELVE_DISC_ALBUM) {
        openLibrary(title)
        compose.clickText(title)
    }

    /** The person's back gesture, once the app has settled. */
    protected fun goBack() {
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
    }

    /** The fake core's line of answers, for a test that holds one back to look at the screen while a call runs. */
    internal val answers: AnswerLine get() = app.answerLine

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
