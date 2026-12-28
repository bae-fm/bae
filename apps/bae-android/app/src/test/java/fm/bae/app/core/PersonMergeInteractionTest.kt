package fm.bae.app.core

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.COLD_ARTIST
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.MARA_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.SECOND_OLDEST_ALBUM
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgePeopleList

/** The person's interactions with merging [HARBOR_ARTIST] with [MARA_ARTIST], in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonMergeInteractionTest : PersonInteraction() {
    private companion object {
        const val TITLE = "Merge $HARBOR_ARTIST with"
        const val QUESTION = "Which name does the page keep?"
    }

    /** The dialog's radio button of the name [name]. */
    private fun isRadio(name: String) = hasText(name) and SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton)

    @Before
    fun openThePage() {
        openBrowseLibrary()
        compose.openArtist(HARBOR_ARTIST)
    }

    private fun openMerge() = compose.chooseOnPerson("Merge…")

    /** Finds [MARA_ARTIST] on the merge screen, whose blank field finds nobody. */
    private fun findMara() {
        openMerge()
        compose.onNode(hasSetTextAction()).performTextInput("Mara")
        compose.waitForIdle()
    }

    private fun pickMara() {
        findMara()
        compose.clickText(MARA_ARTIST)
    }

    @Test
    fun mergeOpensTheScreenThatFindsThePerson() {
        compose.onNodeWithContentDescription("More").performClick()
        compose.waitForIdle()
        perform(
            Interaction.OPEN_MERGE,
            action = { compose.onNodeWithText("Merge…").performClick() },
            shows = {
                compose.onNodeWithText(TITLE).assertIsDisplayed()
                compose.onNode(hasSetTextAction()).assertIsDisplayed()
                compose.onNodeWithText(MARA_ARTIST).assertDoesNotExist()
            },
        )
    }

    @Test
    fun aTypedNameNarrowsThePeople() {
        openMerge()
        perform(
            Interaction.TYPE_MERGE_NAME,
            action = { compose.onNode(hasSetTextAction()).performTextInput("Mara") },
            shows = {
                compose.onNodeWithText(MARA_ARTIST).assertIsDisplayed()
                compose.onNodeWithText(COLD_ARTIST).assertDoesNotExist()
                assertEquals(BridgePeopleList.PersonMerge(personId(HARBOR_ARTIST), "Mara"), peoplePages.mergeQueries.last())
            },
        )
    }

    @Test
    fun backOnTheMergeScreenReturnsToThePage() {
        openMerge()
        perform(
            Interaction.CLOSE_MERGE,
            action = { compose.onNodeWithContentDescription("Back").performClick() },
            shows = {
                compose.onNodeWithText(TITLE).assertDoesNotExist()
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
            },
        )
    }

    @Test
    fun aPickedPersonAsksWhichNameStays() {
        findMara()
        perform(
            Interaction.PICK_MERGE_PERSON,
            action = { compose.onNodeWithText(MARA_ARTIST).performClick() },
            shows = {
                compose.onNodeWithText("Merge $HARBOR_ARTIST and $MARA_ARTIST?").assertIsDisplayed()
                compose.onNodeWithText(QUESTION).assertIsDisplayed()
                // The preview's merged card counts the albums of both: three of one and five of the other.
                compose.onNodeWithText("8").assertIsDisplayed()
                assertEquals(
                    PersonCall.MergePreview(personId(HARBOR_ARTIST), personId(MARA_ARTIST)),
                    peoplePages.calls.first(),
                )
            },
        )
    }

    @Test
    fun theOtherNameCanBeChosen() {
        pickMara()
        perform(
            Interaction.CHOOSE_MERGE_NAME,
            action = { compose.onNode(isRadio(MARA_ARTIST)).performClick() },
            shows = { compose.onNode(isRadio(MARA_ARTIST)).assertIsSelected() },
        )
    }

    @Test
    fun cancelKeepsThePeopleApart() {
        pickMara()
        perform(
            Interaction.CANCEL_MERGE,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = {
                compose.onNodeWithText(QUESTION).assertDoesNotExist()
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
                compose.onNodeWithText("3").assertIsDisplayed()
            },
        )
    }

    @Test
    fun mergeJoinsTheirPages() {
        pickMara()
        perform(
            Interaction.CONFIRM_MERGE,
            action = { compose.onNodeWithText("Merge").performClick() },
            shows = {
                compose.onNodeWithText(QUESTION).assertDoesNotExist()
                compose.onNodeWithText(SECOND_OLDEST_ALBUM).assertIsDisplayed()
                compose.onNode(hasText(HARBOR_ARTIST) and !hasClickAction()).assertIsDisplayed()
                compose.onNodeWithText("8").assertIsDisplayed()
                assertEquals(
                    PersonCall.Merge(personId(HARBOR_ARTIST), personId(MARA_ARTIST), BridgeKeptName.THIS),
                    peoplePages.calls.last(),
                )
            },
        )
    }
}
