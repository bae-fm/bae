package fm.bae.app.core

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
import fm.bae.app.BrowseTestApp
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's interactions with a person's page menu and editor, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseTestApp::class, qualifiers = "w411dp-h914dp")
class PersonEditInteractionTest : InteractionOnCore() {
    private companion object {
        const val OTHER_NAME = "H. K. Choir"
        const val RENAMED = "The Harbor Choir"
    }

    @Before
    fun openTheLibrary() {
        compose.startOnTheBrowser()
    }

    private fun openEditor() {
        compose.openArtist(HARBOR_ARTIST)
        compose.chooseOnPerson("Edit…")
    }

    private fun openEditorWithAnOtherName() {
        compose.describeArtist(HARBOR_ARTIST, otherNames = listOf(OTHER_NAME))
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
    fun closeLeavesTheEditor() {
        openEditor()
        perform(
            Interaction.CLOSE_PERSON_EDIT,
            action = { compose.onNodeWithContentDescription("Close").performClick() },
            shows = {
                compose.onNodeWithText("Save").assertDoesNotExist()
                compose.onNodeWithText("See all").assertIsDisplayed()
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
            },
        )
    }

    @Test
    fun aLanguageShowsItsOwnFields() {
        compose.setLibraryLanguages("en", "sv")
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
