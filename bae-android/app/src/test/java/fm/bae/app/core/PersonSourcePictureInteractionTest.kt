package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CatalogTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's interactions with a source's picture on the pictures screen, on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = CatalogTestApp::class, qualifiers = "w411dp-h914dp")
class PersonSourcePictureInteractionTest : CatalogInteraction() {
    @Before
    fun openThePictures() {
        openEditor(linked = true)
        compose.clickText("Browse sources…")
        compose.waitUntilShows(pictureTile)
        compose.waitForIdle()
        compose.onAllNodes(pictureTile).assertCountEquals(1)
    }

    @Test
    fun aTapOnASourcesPictureOffersKeep() {
        perform(
            Interaction.OPEN_SOURCE_PICTURE,
            action = { compose.onNode(pictureTile).performClick() },
            shows = {
                compose.onNodeWithText("From Wikimedia Commons, not kept").assertIsDisplayed()
                compose.onNodeWithText("Keep").assertIsEnabled()
            },
        )
    }

    @Test
    fun keepKeepsTheSourcesPicture() {
        compose.onNode(pictureTile).performClick()
        compose.waitForIdle()
        perform(
            Interaction.KEEP_SOURCE_PICTURE,
            action = {
                compose.onNodeWithText("Keep").performClick()
                compose.waitUntilGone(hasText("Keep"))
            },
            shows = { compose.onNode(hasText("Kept") and hasClickAction()).assertIsNotEnabled() },
        )
    }
}
