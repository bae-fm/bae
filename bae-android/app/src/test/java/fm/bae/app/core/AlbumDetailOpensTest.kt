package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.CoreAnswered
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import fm.bae.app.ui.work.WorkCounter
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person opens the album of twelve discs from its card in the library, and its detail shows its tracks. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumDetailOpensTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theDetailShowsTheAlbumsTracks() {
        val app = compose.activity.application as BaeTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        // The app opens its library on its own threads before the app counts any wait, so the test waits for the
        // card the library shows.
        compose.waitUntil(HANG_GUARD_MS) {
            compose.onAllNodesWithText(TWELVE_DISC_ALBUM).fetchSemanticsNodes().isNotEmpty()
        }
        compose.waitForIdle()

        val counter = WorkCounter.start { compose.mainClock.currentTime }
        try {
            compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
            compose.waitForIdle()
        } finally {
            WorkCounter.stop()
        }

        compose.onNodeWithText("$TWELVE_DISC_ALBUM Track 1-01").assertIsDisplayed()
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.OPEN_ALBUM_DETAIL, counter))
    }
}
