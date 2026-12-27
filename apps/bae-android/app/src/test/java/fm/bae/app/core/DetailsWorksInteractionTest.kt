package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FIRST_PART
import fm.bae.app.OTHER_SUITE_ALBUM
import fm.bae.app.SECOND_PART
import fm.bae.app.SuiteFakeApp
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with an album's details (its works, a catalog link and the Discogs data notice), in the
 * app's own activity over a fake core that answers the album's details and the page of the work a part belongs to.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SuiteFakeApp::class, qualifiers = "w411dp-h914dp")
class DetailsWorksInteractionTest : InteractionOnFake() {
    @Test
    fun aTapOnAPartInAnAlbumsDetailsOpensTheWorkItIsPartOf() {
        openAlbum(OTHER_SUITE_ALBUM)
        compose.list().performScrollToNode(hasText(FIRST_PART))
        compose.waitForIdle()

        perform(
            Interaction.OPEN_PART_FROM_DETAILS,
            action = { compose.onNodeWithText(FIRST_PART, useUnmergedTree = true).performClick() },
            // The work's own page lists both parts and the releases that perform them.
            shows = {
                compose.onNodeWithText("Releases").assertIsDisplayed()
                compose.onNodeWithText(SECOND_PART).assertIsDisplayed()
            },
        )
    }

    @Test
    fun aCatalogLinkThatNoAppOpensSaysSo() {
        openAlbum(OTHER_SUITE_ALBUM)
        compose.list().performScrollToNode(hasText("Discogs"))
        compose.waitForIdle()
        compose.refuseToOpenPages()
        perform(
            Interaction.OPEN_CATALOG_LINK_WITH_NO_APP,
            action = { compose.onNodeWithText("Discogs").performClick() },
            shows = { compose.onNodeWithText(NO_APP).assertIsDisplayed() },
        )
    }

    @Test
    fun aTapOnTheDiscogsNoticeOpensItsPage() {
        openAlbum(OTHER_SUITE_ALBUM)
        compose.list().performScrollToNode(hasText(DISCOGS_NOTICE))
        compose.waitForIdle()
        perform(
            Interaction.OPEN_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(DISCOGS_NOTICE).performClick() },
            shows = { assertEquals("https://example.com/discogs", compose.openedAddress()) },
        )
    }

    @Test
    fun aDiscogsNoticeThatNoAppOpensSaysSo() {
        openAlbum(OTHER_SUITE_ALBUM)
        compose.list().performScrollToNode(hasText(DISCOGS_NOTICE))
        compose.waitForIdle()
        compose.refuseToOpenPages()
        perform(
            Interaction.OPEN_DISCOGS_NOTICE_WITH_NO_APP,
            action = { compose.onNodeWithText(DISCOGS_NOTICE).performClick() },
            shows = { compose.onNodeWithText(NO_APP).assertIsDisplayed() },
        )
    }

    private companion object {
        const val DISCOGS_NOTICE = "Data provided by Discogs."
    }
}
