package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertHasNoClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.pressKey
import fm.bae.app.BAND_SITE
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CATALOG_NAME
import fm.bae.app.DISCOGS_BIO
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.WIKIPEDIA_BIO
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.PersonNoticeInteraction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the source menus of the editor's name, bio and links, over the fake core. The record's
 * link gave the person Wikipedia's bio, so a pick of Discogs' changes the field.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonSourceMenuInteractionTest : CatalogInteraction() {
    /** The editor's fields with a source menu, in the order of their source buttons. */
    private enum class Field { NAME, BIO, LINKS }

    private fun sourceButton(field: Field) = compose.onAllNodesWithContentDescription("Source")[field.ordinal]

    private fun openEditorAt(field: Field) {
        openEditor(linked = true)
        sourceButton(field).performScrollTo()
        compose.waitForIdle()
    }

    /** Opens the editor of a person who links a Discogs record beside their MusicBrainz one, at the bio. */
    private fun openEditorWithBothRecordsAtBio() {
        openBrowseLibrary()
        peoplePages.seedLink(personId(HARBOR_ARTIST))
        peoplePages.seedDiscogsRecord(personId(HARBOR_ARTIST), Uri.parse("https://www.discogs.com/artist/1"), nameFromDiscogs = false)
        compose.openArtistEditor(HARBOR_ARTIST)
        sourceButton(Field.BIO).performScrollTo()
        compose.waitForIdle()
    }

    /** Opens [field]'s menu and waits until it shows [answer]. */
    private fun openAnsweredMenu(
        field: Field,
        answer: String,
    ) {
        openEditorAt(field)
        sourceButton(field).performClick()
        compose.waitUntilShows(hasText(answer, substring = true))
    }

    @OptIn(ExperimentalTestApi::class)
    @Test
    fun aPersonWithNoLinkedRecordHasOneLineThatPicksNothing() {
        openEditor(linked = false)
        sourceButton(Field.NAME).performScrollTo()
        compose.waitForIdle()
        perform(
            Interaction.OPEN_NAME_MENU,
            action = { sourceButton(Field.NAME).performClick() },
            shows = {
                compose.onNodeWithText("No linked record").assertIsDisplayed().assertHasNoClickAction()
                assertEquals(listOf(PersonCall.SourceMenus(personId(HARBOR_ARTIST), null)), peoplePages.calls)
            },
        )

        compose.onNode(isPopup()).performKeyInput {
            pressKey(Key.DirectionDown)
            pressKey(Key.DirectionUp)
            pressKey(Key.Enter)
        }
        compose.waitForIdle()

        // The keys picked nothing: the menu is still open with its line.
        compose.onNodeWithText("No linked record").assertIsDisplayed()
        assertEquals(listOf(PersonCall.SourceMenus(personId(HARBOR_ARTIST), null)), peoplePages.calls)
    }

    @Test
    fun aMenuThatShowsDiscogsBioEndsWithTheNotice() {
        val recordPage = "https://www.discogs.com/artist/1"
        val notice = "Data provided by Discogs."
        openBrowseLibrary()
        peoplePages.seedDiscogsRecord(personId(HARBOR_ARTIST), Uri.parse(recordPage), nameFromDiscogs = false)
        compose.openArtistEditor(HARBOR_ARTIST)
        sourceButton(Field.BIO).performScrollTo()
        compose.waitForIdle()
        compose.onNodeWithText(notice).assertDoesNotExist()
        sourceButton(Field.BIO).performClick()
        compose.waitUntilShows(hasText(DISCOGS_BIO))

        perform(
            PersonNoticeInteraction.OPEN_SOURCE_MENU_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(notice).performClick() },
            shows = { assertEquals(recordPage, compose.openedAddress()) },
        )

        // The picked bio is Discogs', so the notice then follows the fields.
        compose.onNodeWithText(DISCOGS_BIO).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(notice).assertExists()
    }

    @Test
    fun theNamesMenuShowsEachSourcesName() {
        openEditorAt(Field.NAME)
        perform(
            Interaction.OPEN_NAME_MENU,
            action = { sourceButton(Field.NAME).performClick() },
            shows = {
                compose.onNodeWithText(CATALOG_NAME).assertIsDisplayed()
                compose.onNodeWithText("No name").assertIsDisplayed()
                assertEquals(listOf(PersonCall.SourceMenus(personId(HARBOR_ARTIST), null)), peoplePages.calls)
            },
        )
    }

    @Test
    fun theBiosMenuShowsEachSourcesBio() {
        openEditorWithBothRecordsAtBio()
        perform(
            Interaction.OPEN_BIO_MENU,
            action = { sourceButton(Field.BIO).performClick() },
            shows = {
                compose.onNodeWithText(DISCOGS_BIO).assertIsDisplayed()
                // The field's own text and the text of Wikipedia's row.
                compose.onAllNodesWithText(WIKIPEDIA_BIO).assertCountEquals(2)
                assertEquals(listOf(PersonCall.SourceMenus(personId(HARBOR_ARTIST), null)), peoplePages.calls)
            },
        )
    }

    @Test
    fun theLinksMenuShowsEachSourcesLinks() {
        openEditorAt(Field.LINKS)
        perform(
            Interaction.OPEN_LINKS_MENU,
            action = { sourceButton(Field.LINKS).performClick() },
            shows = {
                compose.onNodeWithText(BAND_SITE, substring = true).assertIsDisplayed()
                compose.onNodeWithText("en.wikipedia.org", substring = true).assertIsDisplayed()
                assertEquals(listOf(PersonCall.SourceMenus(personId(HARBOR_ARTIST), null)), peoplePages.calls)
            },
        )
    }

    @Test
    fun aPickedNameShowsInItsField() {
        openAnsweredMenu(Field.NAME, CATALOG_NAME)
        perform(
            Interaction.PICK_SOURCE_NAME,
            action = { compose.onNodeWithText(CATALOG_NAME).performClick() },
            shows = {
                compose.onNodeWithText("No name").assertDoesNotExist()
                compose.onNodeWithText(CATALOG_NAME).assertIsDisplayed()
            },
        )
    }

    @Test
    fun aPickedBioShowsInItsField() {
        openEditorWithBothRecordsAtBio()
        sourceButton(Field.BIO).performClick()
        compose.waitUntilShows(hasText(DISCOGS_BIO))
        perform(
            Interaction.PICK_SOURCE_BIO,
            action = { compose.onNodeWithText(DISCOGS_BIO).performClick() },
            shows = {
                compose.onNodeWithText(DISCOGS_BIO).assertIsDisplayed()
                compose.onNodeWithText(WIKIPEDIA_BIO).assertDoesNotExist()
            },
        )
    }

    @Test
    fun pickedLinksShowInTheirField() {
        openAnsweredMenu(Field.LINKS, BAND_SITE)
        perform(
            Interaction.PICK_SOURCE_LINKS,
            action = { compose.onNodeWithText(BAND_SITE, substring = true).performClick() },
            shows = {
                compose.onNodeWithText(BAND_SITE, substring = true).assertIsDisplayed()
                compose.onNodeWithText("en.wikipedia.org", substring = true).assertDoesNotExist()
            },
        )
    }
}
