package fm.bae.app.core

import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasProgressBarRangeInfo
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.height
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FIRST_PART
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.LAST_COMPOSER
import fm.bae.app.NEWEST_WORKS_ALBUM
import fm.bae.app.PARTS_COMPOSER
import fm.bae.app.SECOND_PART
import fm.bae.app.SUITE
import fm.bae.app.UNLISTED_WORK
import fm.bae.app.WorksFakeApp
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.ui.settings.syncLineText
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the composer list and with what a composer's page shows only for a composer, in the
 * app's own activity over the fake core. [PersonPageInteractionTest] tests what every person's page does.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WorksFakeApp::class, qualifiers = "w411dp-h914dp")
class ComposerInteractionTest : InteractionOnFake() {
    private fun showComposers() {
        openLibrary(NEWEST_WORKS_ALBUM)
        compose.chooseView("Albums", "Composers")
    }

    @Test
    fun aTapOnAComposerInTheListOpensTheirPage() {
        showComposers()

        val counter = compose.counting { compose.onNodeWithText(PARTS_COMPOSER).performClick() }

        compose.onNodeWithText(SUITE).assertIsDisplayed()
        compose.onNodeWithText(FIRST_PART).assertIsDisplayed()
        compose.assertBackTo("composers")
        assertWithinBudget(Interaction.OPEN_COMPOSER, counter)
    }

    @Test
    fun backReturnsToTheComposersList() {
        showComposers()
        compose.clickText(PARTS_COMPOSER)

        val counter = compose.counting { compose.onNodeWithContentDescription("Back to composers").performClick() }

        compose.onNodeWithText("Composer 01").assertIsDisplayed()
        compose.onNodeWithText(SUITE).assertDoesNotExist()
        assertWithinBudget(Interaction.CLOSE_COMPOSER, counter)
    }

    @Test
    fun aScrollShowsTheComposersFurtherDown() {
        showComposers()
        compose.onNodeWithText(LAST_COMPOSER).assertDoesNotExist()
        val fullHeight = compose.onNodeWithText("Composers").getUnclippedBoundsInRoot().height

        // The heading's height follows the fling and an animation, so the clock moves only as far as the test says.
        compose.mainClock.autoAdvance = false

        val counter =
            compose.counting {
                compose.list().performTouchInput { swipeUp() }
                compose.mainClock.advanceTimeBy(FLING_AND_HEADING_END_MS)
            }

        compose.onNodeWithText(PARTS_COMPOSER).assertDoesNotExist()
        assertTrue(compose.onNodeWithText("Composers").getUnclippedBoundsInRoot().height < fullHeight)
        assertWithinBudget(Interaction.SCROLL_COMPOSERS, counter)
    }

    @Test
    fun aPullOnTheComposersShowsTheRetryUntilItsPassHasAnswered() {
        showComposers()
        answers.hold("retryNow")
        val retrying = hasProgressBarRangeInfo(ProgressBarRangeInfo.Indeterminate)

        val counter =
            compose.counting {
                compose.list().performTouchInput { swipeDown() }
                compose.waitUntil(HANG_GUARD_MS) { compose.onAllNodes(retrying).fetchSemanticsNodes().isNotEmpty() }
                val session = checkNotNull(AppSessionHolder.currentSession())
                val line = checkNotNull(syncLineText(compose.activity, session.syncStatusStore.line.value))
                compose.onNodeWithText(line).assertIsDisplayed()
                assertTrue(answers.handOnHeld("retryNow"))
            }

        compose.onNode(retrying).assertDoesNotExist()
        assertEquals(1, handle.retriedNow)
        compose.onNodeWithText(PARTS_COMPOSER).assertIsDisplayed()
        assertWithinBudget(Interaction.PULL_TO_RETRY_SYNC_ON_COMPOSERS, counter)
    }

    @Test
    fun aTapOnAPartOnAComposersPageOpensTheWorkItIsPartOf() {
        showComposers()
        compose.clickText(PARTS_COMPOSER)

        val counter = compose.counting { compose.onNodeWithText(FIRST_PART).performClick() }

        // The work's own page lists both parts and the releases that perform them.
        compose.onNodeWithText("Releases").assertIsDisplayed()
        compose.onNodeWithText(SECOND_PART).assertIsDisplayed()
        compose.onNodeWithText(UNLISTED_WORK).assertDoesNotExist()
        assertWithinBudget(Interaction.OPEN_PART_FROM_PERSON, counter)
    }

    @Test
    fun seeAllListsEveryWork() {
        showComposers()
        compose.clickText(PARTS_COMPOSER)
        compose.onNodeWithText(UNLISTED_WORK).assertDoesNotExist()

        val counter = compose.counting { compose.onNodeWithText("See all").performClick() }

        compose.onNodeWithText("Works · $PARTS_COMPOSER").assertIsDisplayed()
        compose.list().performScrollToNode(hasText(UNLISTED_WORK))
        compose.onNodeWithText(UNLISTED_WORK).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_WORKS_SECTION, counter)
    }

    private companion object {
        /** Longer than the fling of one swipe and the heading's animation after it. */
        const val FLING_AND_HEADING_END_MS = 5_000L
    }
}
