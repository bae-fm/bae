package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.PersonNoticeInteraction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's interactions with a person's page menu and editor, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonEditInteractionTest : PersonInteraction() {
    private companion object {
        const val OTHER_NAME = "H. K. Choir"
        const val RENAMED = "The Harbor Choir"
        const val NOTICE = "Data provided by Discogs."
        const val RECORD_PAGE = "https://www.discogs.com/artist/1"
    }

    @Before
    fun openTheLibrary() {
        openBrowseLibrary()
    }

    private fun openEditor() = compose.openArtistEditor(HARBOR_ARTIST)

    private fun openEditorWithAnOtherName() {
        peoplePages.describe(personId(HARBOR_ARTIST), listOf(OTHER_NAME), bio = null, links = emptyList())
        openEditor()
        compose.onNodeWithText("+ Add").performScrollTo()
        compose.waitForIdle()
    }

    private fun typeAnotherName() {
        compose.onNode(hasSetTextAction() and hasText("Another name")).performScrollTo().performTextInput(OTHER_NAME)
        compose.waitForIdle()
    }

    @Test
    fun theMenuButtonOffersEditAndMerge() {
        compose.openArtist(HARBOR_ARTIST)
        perform(
            Interaction.OPEN_PERSON_OPTIONS,
            action = { compose.onNodeWithContentDescription("More").performClick() },
            shows = {
                compose.onNodeWithText("Edit…").assertIsDisplayed()
                compose.onNodeWithText("Merge…").assertIsDisplayed()
            },
        )
    }

    @Test
    fun editOpensTheEditor() {
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription("More").performClick()
        compose.waitForIdle()
        perform(
            Interaction.OPEN_PERSON_EDIT,
            action = { compose.onNodeWithText("Edit…").performClick() },
            shows = {
                compose.onNodeWithText("Edit").assertIsDisplayed()
                compose.onNodeWithText("Save").assertIsDisplayed()
                compose.onNodeWithText("Browse sources…").assertIsDisplayed()
            },
        )
    }

    @Test
    fun aTapOnTheNoticeAfterTheFieldsOpensTheRecordPage() {
        peoplePages.seedDiscogsRecord(personId(HARBOR_ARTIST), Uri.parse(RECORD_PAGE), nameFromDiscogs = true)
        openEditor()
        compose.onNodeWithText(NOTICE).performScrollTo()
        compose.waitForIdle()
        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(NOTICE).performClick() },
            shows = { assertEquals(RECORD_PAGE, compose.openedAddress()) },
        )
    }

    @Test
    fun anEditorWithNothingFromDiscogsHasNoNotice() {
        openEditor()
        compose.onNodeWithText("Browse sources…").assertIsDisplayed()
        compose.onNodeWithText(NOTICE).assertDoesNotExist()
    }

    @Test
    fun closeLeavesTheEditor() {
        openEditor()
        perform(
            Interaction.CLOSE_PERSON_EDIT,
            action = { compose.onNodeWithContentDescription("Close").performClick() },
            shows = {
                compose.onNodeWithText("Save").assertDoesNotExist()
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
            },
        )
    }

    @Test
    fun addPutsTheTypedNameInTheList() {
        openEditor()
        typeAnotherName()
        compose.onNodeWithText("+ Add").performScrollTo()
        compose.waitForIdle()
        perform(
            Interaction.ADD_OTHER_NAME,
            action = { compose.onNodeWithText("+ Add").performClick() },
            shows = { compose.onNode(hasSetTextAction() and hasText("Other name")).assert(hasText(OTHER_NAME)) },
        )
    }

    @Test
    fun aNameTypedOverAnOtherNameShowsInItsField() {
        openEditorWithAnOtherName()
        perform(
            Interaction.RENAME_OTHER_NAME,
            action = { compose.onNode(hasSetTextAction() and hasText(OTHER_NAME)).performTextReplacement(RENAMED) },
            shows = { compose.onNode(hasSetTextAction() and hasText(RENAMED)).assertIsDisplayed() },
        )
    }

    @Test
    fun removeTakesTheOtherNameOutOfTheList() {
        openEditorWithAnOtherName()
        perform(
            Interaction.REMOVE_OTHER_NAME,
            action = { compose.onNodeWithText("Remove").performClick() },
            shows = {
                compose.onNodeWithText(OTHER_NAME).assertDoesNotExist()
                compose.onNodeWithText("Remove").assertDoesNotExist()
            },
        )
    }

    @Test
    fun saveWritesTheNameTheyTyped() {
        openEditor()
        typeAnotherName()
        perform(
            Interaction.SAVE_PERSON_EDIT,
            action = { compose.onNodeWithText("Save").performClick() },
            shows = {
                compose.onNodeWithText("Save").assertDoesNotExist()
                compose.onNodeWithText("Also known as $OTHER_NAME").assertIsDisplayed()
                val call = peoplePages.calls.single() as PersonCall.Edit
                assertEquals(personId(HARBOR_ARTIST), call.id)
                assertEquals(listOf(OTHER_NAME), call.edit.addedNames)
            },
        )
    }

    @Test
    fun aLanguageShowsItsOwnFields() {
        peoplePages.offersSwedish = true
        openEditor()
        compose.onNodeWithText("Svenska").performScrollTo()
        compose.waitForIdle()
        perform(
            Interaction.SWITCH_EDIT_LANGUAGE,
            action = { compose.onNodeWithText("Svenska").performClick() },
            shows = { compose.onNodeWithText("Svenska").assertIsSelected() },
        )
    }
}
