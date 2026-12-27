package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeLeft
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FIRST_PICTURE
import fm.bae.app.SECOND_PICTURE
import fm.bae.app.SECOND_RELEASE_TRACKS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.TwoReleasesFakeApp
import fm.bae.app.fakecore.ReleaseGalleryPictures
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the gallery of a release's pictures, which the album's cover opens, in the app's
 * own activity over a fake core that answers the gallery of the release and records the picture each turn focuses.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoReleasesFakeApp::class, qualifiers = "w411dp-h914dp")
class AlbumGalleryInteractionTest : InteractionOnFake() {
    /** The picture on the stage, which its thumbnail, a button of the same name, is not. */
    private val isPicture = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image)

    @Before
    fun showTheReleaseWithPictures() {
        openAlbum()
        compose.onNodeWithText("Release 1").performClick()
        compose.waitForIdle()
        compose.clickText("Release 2")
        compose.waitForText(SECOND_RELEASE_TRACKS.first())
    }

    private fun tapTheCover() = compose.onNodeWithContentDescription(TWELVE_DISC_ALBUM).performClick()

    /** Waits until the gallery shows the picture [name], which the app reads and decodes off the main thread. */
    private fun showsPicture(name: String) {
        compose.waitUntilShows(hasContentDescription(name) and isPicture)
    }

    private fun openTheGallery() {
        tapTheCover()
        compose.waitForIdle()
        showsPicture(FIRST_PICTURE)
    }

    private fun galleryIsClosed() {
        compose.waitUntilGone(isDialog())
        compose.onNodeWithText(SECOND_RELEASE_TRACKS.first()).assertIsDisplayed()
    }

    /** The pictures the app asked the gallery to show, in order, with none for the picture the gallery opens on. */
    private fun focusedPictures() =
        handle
            .albums()
            .galleryReads
            .last()
            .requests
            .map { (release, focus) ->
                assertEquals(RunLibrary.SECOND_RELEASE_ID, release)
                focus
            }

    @Test
    fun aTapOnTheCoverOpensTheGallery() =
        perform(
            Interaction.OPEN_GALLERY,
            action = { tapTheCover() },
            shows = {
                showsPicture(FIRST_PICTURE)
                compose.onNodeWithContentDescription("Close").assertIsDisplayed()
                compose.onNodeWithText("Your files").assertIsDisplayed()
            },
        )

    @Test
    fun aTapOnTheDiscogsNoticeOpensItsPageAndLeavesTheGalleryOpen() {
        handle.albums().model(RunLibrary.ALBUM_ID).discogsCover = Uri.parse("https://example.com/discogs")
        openTheGallery()
        perform(
            Interaction.OPEN_GALLERY_DISCOGS_NOTICE,
            action = { compose.onNodeWithText("Data provided by Discogs.").performClick() },
            shows = {
                assertEquals("https://example.com/discogs", compose.openedAddress())
                showsPicture(FIRST_PICTURE)
            },
        )
    }

    @Test
    fun closeClosesTheGallery() {
        openTheGallery()
        perform(
            Interaction.CLOSE_GALLERY,
            action = { compose.onNodeWithContentDescription("Close").performClick() },
            shows = { galleryIsClosed() },
        )
    }

    @Test
    fun aTapOffThePictureClosesTheGallery() {
        openTheGallery()
        perform(
            Interaction.TAP_OFF_GALLERY_PICTURE,
            // The top left of the stage, above the picture and away from Close.
            action = { compose.onNode(isDialog()).performTouchInput { click(Offset(8f, 8f)) } },
            shows = { galleryIsClosed() },
        )
    }

    @Test
    fun aSwipeDownClosesTheGallery() {
        openTheGallery()
        perform(
            Interaction.SWIPE_GALLERY_CLOSED,
            action = { compose.onNode(isDialog()).performTouchInput { swipeDown() } },
            shows = { galleryIsClosed() },
        )
    }

    @Test
    fun aSwipeShowsTheNextPicture() {
        openTheGallery()
        perform(
            Interaction.SWIPE_GALLERY_PICTURE,
            action = { compose.onNode(isDialog()).performTouchInput { swipeLeft() } },
            shows = { showsPicture(SECOND_PICTURE) },
        )
        assertEquals(listOf(null, ReleaseGalleryPictures.key(SECOND_PICTURE)), focusedPictures())
    }

    @Test
    fun aTapOnAThumbnailShowsItsPicture() {
        openTheGallery()
        perform(
            Interaction.PICK_GALLERY_THUMBNAIL,
            action = { compose.onNodeWithContentDescription(SECOND_PICTURE).performClick() },
            shows = { showsPicture(SECOND_PICTURE) },
        )
        assertEquals(listOf(null, ReleaseGalleryPictures.key(SECOND_PICTURE)), focusedPictures())
    }

    @Test
    fun aDoubleTapZoomsThePictureSoASwipeMovesAroundIt() {
        openTheGallery()
        perform(
            Interaction.ZOOM_GALLERY_PICTURE,
            action = {
                compose.onNode(hasContentDescription(FIRST_PICTURE) and isPicture).performTouchInput { doubleClick() }
            },
            shows = {
                compose.onNode(isDialog()).performTouchInput { swipeLeft() }
                compose.waitForIdle()
                showsPicture(FIRST_PICTURE)
            },
        )
        assertEquals(listOf<Any?>(null), focusedPictures())
    }
}
