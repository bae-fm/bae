package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import fm.bae.app.BAND_RECORD
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CATALOG_NAME
import fm.bae.app.CatalogTestApp
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.MATCH_NOTE
import fm.bae.app.OTHER_MATCH
import fm.bae.app.OTHER_SEARCH
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's interactions that link a person to a catalog's record from the editor, on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = CatalogTestApp::class, qualifiers = "w411dp-h914dp")
class PersonLinkInteractionTest : CatalogInteraction() {
    private val link = "Link MusicBrainz…"

    private fun scrollTo(text: String) {
        compose.onNodeWithText(text).performScrollTo()
        compose.waitForIdle()
    }

    private fun openSearch() {
        openEditor(linked = false)
        scrollTo(link)
        compose.onNodeWithText(link).performClick()
        compose.waitUntilShows(hasText(CATALOG_NAME))
    }

    @Test
    fun linkOpensTheSearchForThePersonsName() {
        openEditor(linked = false)
        scrollTo(link)
        perform(
            Interaction.OPEN_PERSON_LINK,
            action = { asks(hasText(CATALOG_NAME)) { compose.onNodeWithText(link).performClick() } },
            shows = {
                compose.onNodeWithText("Link MusicBrainz").assertIsDisplayed()
                compose.onNode(hasSetTextAction() and hasText(HARBOR_ARTIST)).assertIsDisplayed()
                compose.onNodeWithText(MATCH_NOTE).assertIsDisplayed()
            },
        )
    }

    @Test
    fun aTypedNameListsItsMatches() {
        openSearch()
        perform(
            Interaction.SEARCH_PERSON_LINK,
            action = {
                asks(hasText(OTHER_MATCH)) {
                    compose.onNode(hasSetTextAction()).performTextReplacement(OTHER_SEARCH)
                    compose.waitForIdle()
                    finishTypingPause()
                }
            },
            shows = {
                compose.onNodeWithText(OTHER_MATCH).assertIsDisplayed()
                compose.onNodeWithText(CATALOG_NAME).assertDoesNotExist()
            },
        )
    }

    @Test
    fun pickingAMatchLinksItAndReturnsToTheEditor() {
        openSearch()
        perform(
            Interaction.PICK_PERSON_LINK,
            action = {
                compose.onNodeWithText(CATALOG_NAME).performClick()
                compose.waitUntilShows(hasText(BAND_RECORD))
            },
            shows = {
                compose.onNodeWithText("Save").assertIsDisplayed()
                compose.onNodeWithText(BAND_RECORD).assertExists()
                compose.onNodeWithText(link).assertDoesNotExist()
            },
        )
    }

    @Test
    fun backOnTheSearchReturnsToTheEditor() {
        openSearch()
        perform(
            Interaction.CLOSE_PERSON_LINK,
            action = { compose.onNodeWithContentDescription("Back").performClick() },
            shows = {
                compose.onNodeWithText("Link MusicBrainz").assertDoesNotExist()
                compose.onNodeWithText("Save").assertIsDisplayed()
                compose.onNodeWithText(link).assertExists()
            },
        )
    }

    @Test
    fun aTapOnALinkedRecordOpensItsPage() {
        openEditor(linked = true)
        scrollTo(BAND_RECORD)
        perform(
            Interaction.OPEN_LINKED_RECORD,
            action = { compose.onNodeWithText(BAND_RECORD).performClick() },
            shows = { assertEquals("https://musicbrainz.org/artist/$BAND_RECORD", compose.openedAddress()) },
        )
    }
}
