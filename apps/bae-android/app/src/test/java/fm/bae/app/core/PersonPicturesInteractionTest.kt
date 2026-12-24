package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.data.TestImages
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import uniffi.bae_bridge_shared.BridgePictureFit
import uniffi.bae_bridge_shared.BridgePictureSlot
import kotlin.math.roundToInt

/**
 * The person's interactions with a person's kept pictures, from the editor, in the app's own activity over the fake core.
 * The person links no catalog record, so no source shows a picture.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonPicturesInteractionTest : PersonInteraction() {
    @Before
    fun openTheLibrary() {
        openBrowseLibrary()
    }

    private fun openEditor() = compose.openArtistEditor(HARBOR_ARTIST)

    /** Opens the pictures screen of an artist with two kept pictures, once both show. */
    private fun openTwoPictures() {
        peoplePages.seedTwoPictures(personId(HARBOR_ARTIST))
        openEditor()
        compose.clickText("Browse sources…")
        compose.onAllNodes(pictureTile).assertCountEquals(2)
    }

    private fun openSecondPicture() {
        compose.onAllNodes(pictureTile)[1].performClick()
        compose.waitForIdle()
    }

    /** How far from the screen's left edge the main picture's chip is, which tells which tile is the main one. */
    private fun mainChipLeft(): Float =
        measurePictureLayout {
            compose
                .onNodeWithText("Main")
                .fetchSemanticsNode()
                .boundsInRoot.left
        }

    private fun <T> measurePictureLayout(measure: () -> T): T {
        val clock = compose.mainClock
        val autoAdvance = clock.autoAdvance
        clock.autoAdvance = false
        return try {
            clock.advanceTimeByFrame()
            measure()
        } finally {
            clock.autoAdvance = autoAdvance
        }
    }

    @Test
    fun browseSourcesOpensThePictures() {
        openEditor()
        perform(
            Interaction.OPEN_PERSON_PICTURES,
            action = { compose.onNodeWithText("Browse sources…").performClick() },
            shows = {
                compose.onNodeWithText("Pictures").assertIsDisplayed()
                compose.onNodeWithText("Kept").assertIsDisplayed()
                assertEquals(listOf(PersonCall.SourcePictures(personId(HARBOR_ARTIST))), peoplePages.calls)
            },
        )
    }

    @Test
    fun closeOnThePicturesReturnsToTheEditor() {
        openEditor()
        compose.clickText("Browse sources…")
        perform(
            Interaction.CLOSE_PERSON_PICTURES,
            action = { compose.onNodeWithContentDescription("Close").performClick() },
            shows = {
                compose.onNodeWithText("Kept").assertDoesNotExist()
                compose.onNodeWithText("Save").assertIsDisplayed()
            },
        )
    }

    @Test
    fun addPictureKeepsThePickedImage() {
        val picked = TestImages.jpeg(64)
        openEditor()
        compose.clickText("Browse sources…")
        perform(
            Interaction.ADD_PERSON_PICTURE,
            action = { compose.pickPhoto(picked) { compose.onNodeWithText("Add picture…").performClick() } },
            shows = {
                compose.onNodeWithText("Main").assertIsDisplayed()
                compose.onAllNodes(pictureTile).assertCountEquals(1)
                assertEquals(PersonCall.KeepPicture(personId(HARBOR_ARTIST), picked.toList(), null), peoplePages.calls.drop(1).single())
                val type = BridgeLibraryImageType.PERSON_PICTURE
                val picture = BridgeImageRef("person-picture-1", "person-picture-1", type)
                val pixels =
                    measurePictureLayout {
                        compose
                            .onAllNodes(pictureTile)[0]
                            .fetchSemanticsNode()
                            .boundsInRoot.width
                            .roundToInt()
                            .toUInt()
                    }
                assertEquals(
                    listOf(FakeAppHandle.LibraryImageCall(picture, BridgePictureSlot(pixels, BridgePictureFit.COVER))),
                    handle.libraryImageCalls.filter { it.image.imageType == type },
                )
            },
        )
    }

    @Test
    fun aTapOnAPictureShowsItsActions() {
        openTwoPictures()
        perform(
            Interaction.OPEN_PERSON_PICTURE,
            action = { compose.onAllNodes(pictureTile)[1].performClick() },
            shows = {
                compose.onNodeWithText("Kept in your library").assertIsDisplayed()
                compose.onNodeWithText("Use as main").assertIsDisplayed()
                compose.onNodeWithText("Remove").assertIsDisplayed()
            },
        )
    }

    @Test
    fun closeOnAPictureReturnsToThePictures() {
        openTwoPictures()
        openSecondPicture()
        perform(
            Interaction.CLOSE_PERSON_PICTURE,
            // The viewer's Close is over the screen's own, which comes first.
            action = { compose.onAllNodes(hasContentDescription("Close"))[1].performClick() },
            shows = {
                compose.onNodeWithText("Kept in your library").assertDoesNotExist()
                compose.onAllNodes(pictureTile).assertCountEquals(2)
            },
        )
    }

    @Test
    fun useAsMainMakesThePictureTheMainOne() {
        openTwoPictures()
        val before = mainChipLeft()
        openSecondPicture()
        perform(
            Interaction.USE_PICTURE_AS_MAIN,
            action = { compose.onNodeWithText("Use as main").performClick() },
            shows = {
                compose.onNodeWithText("Kept in your library").assertDoesNotExist()
                assertTrue(mainChipLeft() > before)
                assertEquals(PersonCall.MainPicture(personId(HARBOR_ARTIST), "person-picture-2"), peoplePages.calls.drop(1).single())
            },
        )
        compose.onAllNodes(pictureTile)[1].performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Use as main").assertIsNotEnabled()
    }

    @Test
    fun removeMakesTheRemainingPictureMain() {
        openTwoPictures()
        compose.onAllNodes(pictureTile)[0].performClick()
        compose.waitForIdle()
        perform(
            Interaction.REMOVE_PERSON_PICTURE,
            action = { compose.onNodeWithText("Remove").performClick() },
            shows = {
                compose.onNodeWithText("Kept in your library").assertDoesNotExist()
                compose.onAllNodes(pictureTile).assertCountEquals(1)
                compose.onNodeWithText("1").assertIsDisplayed()
                compose.onNodeWithText("Main").assertIsDisplayed()
                assertEquals(PersonCall.RemovePicture(personId(HARBOR_ARTIST), "person-picture-1"), peoplePages.calls.drop(1).single())
            },
        )
    }
}
