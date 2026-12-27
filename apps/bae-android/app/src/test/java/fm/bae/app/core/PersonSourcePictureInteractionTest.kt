package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.fakecore.PersonPages
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.PersonNoticeInteraction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person's interactions with a source's picture on the pictures screen, over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonSourcePictureInteractionTest : CatalogInteraction() {
    @Before
    fun openThePictures() {
        openEditor(linked = true)
        compose.clickText("Browse sources…")
        compose.waitUntilShows(pictureTile)
        compose.waitForIdle()
        compose.onAllNodes(pictureTile).assertCountEquals(1)
        val person = personId(HARBOR_ARTIST)
        assertEquals(listOf(PersonCall.SourcePictures(person)), peoplePages.calls.filterIsInstance<PersonCall.SourcePictures>())
        assertEquals(
            listOf(PersonCall.SourcePictureBytes(PersonPages.SOURCE_PICTURE)),
            peoplePages.calls.filterIsInstance<PersonCall.SourcePictureBytes>(),
        )
    }

    @Test
    fun aTapOnASourcesPictureOffersKeep() {
        perform(
            Interaction.OPEN_SOURCE_PICTURE,
            action = { compose.onNode(pictureTile).performClick() },
            shows = {
                compose.onNodeWithText("From Wikimedia Commons, not kept").assertIsDisplayed()
                compose.onNodeWithText("Data provided by Discogs.").assertDoesNotExist()
                compose.onNodeWithText("Keep").assertIsEnabled()
                assertEquals(
                    listOf(PersonCall.SourcePictureKept(personId(HARBOR_ARTIST), PersonPages.SOURCE_PICTURE)),
                    peoplePages.calls.filterIsInstance<PersonCall.SourcePictureKept>(),
                )
            },
        )
    }

    @Test
    fun aTapOnTheDiscogsNoticesOfThePicturesOpensTheirPage() {
        val notice = "Data provided by Discogs."
        val page = "https://www.discogs.com/artist/1"
        compose.onNodeWithText(notice).assertDoesNotExist()
        peoplePages.showDiscogsPictures(personId(HARBOR_ARTIST), Uri.parse(page))
        compose.waitUntilShows(hasText(notice))
        compose.waitForIdle()

        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(notice).performScrollTo().performClick() },
            shows = { assertEquals(page, compose.openedAddress()) },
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
            shows = {
                compose.onNode(hasText("Kept") and hasClickAction()).assertIsNotEnabled()
                assertEquals(
                    PersonCall.KeepSource(personId(HARBOR_ARTIST), PersonPages.SOURCE_PICTURE),
                    peoplePages.calls.filterIsInstance<PersonCall.KeepSource>().single(),
                )
            },
        )
        compose.onAllNodes(hasContentDescription("Close"))[1].performClick()
        compose.onAllNodesWithText("Kept").assertCountEquals(2)
    }
}
