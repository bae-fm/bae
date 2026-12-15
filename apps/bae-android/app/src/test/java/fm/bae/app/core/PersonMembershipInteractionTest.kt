package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import fm.bae.app.BAND_MEMBER
import fm.bae.app.BAND_RECORD
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CatalogTestApp
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's taps between a band's page and a member's, on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = CatalogTestApp::class, qualifiers = "w411dp-h914dp")
class PersonMembershipInteractionTest : CatalogInteraction() {
    @Before
    fun openTheBand() {
        compose.startOnTheBrowser()
        compose.linkArtist(HARBOR_ARTIST, BAND_RECORD)
        compose.openArtist(HARBOR_ARTIST)
        compose.list().performScrollToNode(hasText(BAND_MEMBER))
        compose.waitForIdle()
    }

    @Test
    fun aTapOnAMemberOpensTheirPage() {
        perform(
            Interaction.OPEN_MEMBER_FROM_BAND,
            action = { compose.onNodeWithText(BAND_MEMBER).performClick() },
            shows = {
                compose.onNodeWithText("Member of").assertIsDisplayed()
                compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
                compose.onNodeWithText(HARBOR_ALBUM).assertDoesNotExist()
            },
        )
    }

    @Test
    fun aTapOnABandOpensItsPage() {
        compose.clickText(BAND_MEMBER)
        perform(
            Interaction.OPEN_BAND_FROM_MEMBER,
            action = { compose.onNodeWithText(HARBOR_ARTIST).performClick() },
            shows = {
                compose.onNodeWithText("Member of").assertDoesNotExist()
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
            },
        )
    }
}
