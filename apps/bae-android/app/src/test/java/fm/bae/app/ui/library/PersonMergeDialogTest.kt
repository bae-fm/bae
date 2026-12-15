package fm.bae.app.ui.library

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.MARA_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.core.PersonInteraction
import fm.bae.app.core.chooseOnPerson
import fm.bae.app.core.clickText
import fm.bae.app.core.openArtist
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "en-rUS-w411dp-h914dp")
class PersonMergeDialogTest : PersonInteraction() {
    @Test
    fun retryShowsThePreviewCoreReads() {
        openBrowseLibrary()
        peoplePages.failNextPreview = true
        compose.openArtist(MARA_ARTIST)
        compose.chooseOnPerson("Merge…")
        compose.onNode(hasSetTextAction()).performTextInput(HARBOR_ARTIST.substringBefore(' '))
        compose.clickText(HARBOR_ARTIST)
        compose.onNodeWithText(READ_FAILURE).assertIsDisplayed()
        compose.onNodeWithText("Details").assertIsDisplayed()
        compose.onNodeWithText(MERGED_ALBUMS).assertDoesNotExist()

        perform(
            Interaction.RETRY_MERGE_PREVIEW,
            action = { compose.onNodeWithText("Retry").performClick() },
            shows = {
                compose.onNodeWithText(MERGED_ALBUMS).assertIsDisplayed()
                compose.onNodeWithText("Merge $MARA_ARTIST and $HARBOR_ARTIST?").assertIsDisplayed()
                compose.onNodeWithText(READ_FAILURE).assertDoesNotExist()
                compose.onNodeWithText("Retry").assertDoesNotExist()
                val preview = PersonCall.MergePreview(personId(MARA_ARTIST), personId(HARBOR_ARTIST))
                assertEquals(listOf(preview, preview), peoplePages.calls)
            },
        )
    }

    private companion object {
        const val READ_FAILURE = "Something went wrong reading your library."
        const val MERGED_ALBUMS = "8"
    }
}
