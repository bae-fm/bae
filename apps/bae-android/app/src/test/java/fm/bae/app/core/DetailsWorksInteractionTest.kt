package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FIRST_PART
import fm.bae.app.OTHER_SUITE_ALBUM
import fm.bae.app.SECOND_PART
import fm.bae.app.WorksTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's interactions with the works in an album's details, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WorksTestApp::class, qualifiers = "w411dp-h914dp")
class DetailsWorksInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun aTapOnAPartInAnAlbumsDetailsOpensTheWorkItIsPartOf() {
        compose.startOnTheWorks()
        compose.clickText(OTHER_SUITE_ALBUM)
        compose.list().performScrollToNode(hasText(FIRST_PART))
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText(FIRST_PART, useUnmergedTree = true).performClick() }

        // The work's own page lists both parts and the releases that perform them.
        compose.onNodeWithText("Releases").assertIsDisplayed()
        compose.onNodeWithText(SECOND_PART).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_PART_FROM_DETAILS, counter)
    }
}
