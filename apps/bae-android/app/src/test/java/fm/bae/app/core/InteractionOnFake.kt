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
import fm.bae.app.ui.work.BudgetedInteraction
import org.junit.After
import org.junit.Assert.assertEquals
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

    private val coveredReads = CoveredReads({ app }) { shownContent(compose.activity) }

    /** Fails the test when a screen the person covered or left kept reading, or an uncovered one didn't read again or showed other content. */
    @After
    fun checkCoveredReads() {
        compose.waitForIdle()
        assertEquals(emptyList<String>(), coveredReads.failures)
    }

    /** The open library's fake handle: its state a test changes, and the calls the app made to it. */
    internal val handle: FakeAppHandle get() = checkNotNull(app.openedHandle) { "the app has opened no library" }

    /** Hands on the fake's answers one at a time until the app settles on its first screen. */
    protected fun settleLaunch() {
        compose.registerIdlingResource(
            FakeAnswered(app.answerLine, app.fakeWaits, coveredReads::settled) {
                coveredReads.beforeAnswers()
                beforeAnswer()
            },
        )
        compose.waitForIdle()
    }

    /** Runs before the fake hands on an answer, once the app has drawn what the last one brought. */
    protected open fun beforeAnswer() {}

    /** Settles the first screen and checks that the open library shows [album]. */
    protected fun openLibrary(album: String = TWELVE_DISC_ALBUM) {
        settleLaunch()
        compose.onNodeWithText(album).assertExists()
        checkNotNull(app.screenKeys) { "the library screen handed the test app no back stack" }
    }

    /** Opens the album titled [title], by default the run fixture's, from its card in the library, and waits for the app to settle. */
    protected fun openAlbum(title: String = TWELVE_DISC_ALBUM) {
        openLibrary(title)
        compose.clickText(title)
    }

    /** The person's back gesture, once the app has settled. */
    protected fun goBack() = compose.goBack()

    /** The fake core's line of answers, for a test that holds one back to look at the screen while a call runs. */
    internal val answers: AnswerLine get() = app.answerLine

    /** From the library, opens the person's menu and chooses [item], and waits until the app has settled. */
    protected fun chooseFromPersonMenu(item: String) {
        compose.onNodeWithContentDescription("Your menu").performClick()
        compose.clickText(item)
    }

    /**
     * Does [interaction] by running [action], waits until the app has settled, runs [shows] to check what the screen
     * shows, then fails when a composable or View did more work than [interaction]'s budget.
     */
    protected fun perform(
        interaction: BudgetedInteraction,
        action: () -> Unit,
        shows: () -> Unit,
    ) {
        val counter = compose.counting(action)
        shows()
        assertWithinBudget(interaction, counter)
    }
}
