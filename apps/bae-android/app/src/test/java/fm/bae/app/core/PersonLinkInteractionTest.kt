package fm.bae.app.core

import android.net.Uri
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
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.MATCH_NOTE
import fm.bae.app.OTHER_MATCH
import fm.bae.app.OTHER_SEARCH
import fm.bae.app.PeopleFakeApp
import fm.bae.app.WIKIPEDIA_BIO
import fm.bae.app.data.SEARCH_DEBOUNCE_MS
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.PersonNoticeInteraction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/** The person's interactions that link a person to a catalog's record from the editor, over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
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
        finishSearch(HARBOR_ARTIST)
    }

    private fun finishSearch(name: String) {
        compose.waitForIdle()
        peoplePages.finishCatalogSearch(name)
        compose.waitForIdle()
    }

    @Test
    fun linkOpensTheSearchForThePersonsName() {
        openEditor(linked = false)
        scrollTo(link)
        perform(
            Interaction.OPEN_PERSON_LINK,
            action = {
                compose.onNodeWithText(link).performClick()
                finishSearch(HARBOR_ARTIST)
            },
            shows = {
                compose.onNodeWithText("Link MusicBrainz").assertIsDisplayed()
                compose.onNode(hasSetTextAction() and hasText(HARBOR_ARTIST)).assertIsDisplayed()
                compose.onNodeWithText(MATCH_NOTE).assertIsDisplayed()
                assertEquals(listOf(PersonCall.CatalogSearch(BridgeLookupCatalog.MUSIC_BRAINZ, HARBOR_ARTIST)), peoplePages.calls)
            },
        )
    }

    @Test
    fun aTapOnTheNoticeUnderDiscogsMatchesOpensItsSearch() {
        val searchPage = "https://www.discogs.com/search/?q=Harbor&type=artist"
        openEditor(linked = false)
        peoplePages.catalogSearchPage = Uri.parse(searchPage)
        scrollTo(link)
        compose.onNodeWithText(link).performClick()
        finishSearch(HARBOR_ARTIST)

        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText("Data provided by Discogs.").performClick() },
            shows = { assertEquals(searchPage, compose.openedAddress()) },
        )
    }

    @Test
    fun matchesWithNoDiscogsPageHaveNoNotice() {
        openSearch()
        compose.onNodeWithText(MATCH_NOTE).assertIsDisplayed()
        compose.onNodeWithText("Data provided by Discogs.").assertDoesNotExist()
    }

    @Test
    fun aTypedNameListsItsMatches() {
        openSearch()
        perform(
            Interaction.SEARCH_PERSON_LINK,
            action = {
                compose.onNode(hasSetTextAction()).performTextReplacement(OTHER_SEARCH)
                compose.waitForIdle()
                compose.mainClock.advanceTimeBy(SEARCH_DEBOUNCE_MS)
                finishSearch(OTHER_SEARCH)
            },
            shows = {
                compose.onNodeWithText(OTHER_MATCH).assertIsDisplayed()
                compose.onNodeWithText(CATALOG_NAME).assertDoesNotExist()
                assertEquals(PersonCall.CatalogSearch(BridgeLookupCatalog.MUSIC_BRAINZ, OTHER_SEARCH), peoplePages.calls.last())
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
                compose.onNodeWithText(WIKIPEDIA_BIO).assertExists()
                assertEquals(
                    PersonCall.Link(personId(HARBOR_ARTIST), BridgeLookupCatalog.MUSIC_BRAINZ, BAND_RECORD),
                    peoplePages.calls.last(),
                )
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

    @Test
    fun aTapOnALinkedRecordThatNoAppOpensSaysSo() {
        openEditor(linked = true)
        scrollTo(BAND_RECORD)
        compose.refuseToOpenPages()
        perform(
            Interaction.OPEN_LINKED_RECORD_WITH_NO_APP,
            action = { compose.onNodeWithText(BAND_RECORD).performClick() },
            shows = { compose.onNodeWithText(NO_APP).assertExists() },
        )
    }
}
