package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_RELEASE_TRACKS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.TwoReleasesFakeApp
import fm.bae.app.fakecore.AlbumCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with choosing among the album's releases, in the app's own activity over a fake core
 * whose album has two releases and records which one becomes the primary release.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoReleasesFakeApp::class, qualifiers = "w411dp-h914dp")
class AlbumReleaseInteractionTest : InteractionOnFake() {
    private val first = twelveDiscTrack(1, 1)

    @Before
    fun openTheAlbumsPage() = openAlbum()

    private fun openTheReleaseSheet() {
        compose.onNodeWithContentDescription("Release").performClick()
        compose.waitForIdle()
    }

    @Test
    fun theReleaseButtonOpensTheAlbumsReleases() =
        perform(
            Interaction.OPEN_RELEASE_SHEET,
            action = { openTheReleaseSheet() },
            shows = { compose.onNodeWithText("Release 2").assertIsDisplayed() },
        )

    @Test
    fun aReleaseInTheSheetShowsItsTracks() {
        openTheReleaseSheet()
        perform(
            Interaction.PICK_RELEASE,
            action = { compose.onNodeWithText("Release 2").performClick() },
            shows = {
                compose.waitForText(SECOND_RELEASE_TRACKS.first())
                compose.onNodeWithText(first).assertDoesNotExist()
            },
        )
        assertEquals(emptyList<AlbumCall>(), handle.albums().calls)
    }

    @Test
    fun setAsPrimaryReleaseMakesTheShownReleaseTheAlbumsOwn() {
        openTheReleaseSheet()
        compose.clickText("Release 2")
        compose.waitForText(SECOND_RELEASE_TRACKS.first())
        compose.openAlbumOptions()
        perform(
            Interaction.SET_PRIMARY_RELEASE,
            action = { compose.onNodeWithText("Set as primary release").performClick() },
            shows = { compose.waitUntilGone(hasText("Set as primary release")) },
        )
        assertEquals(listOf(AlbumCall.SetPrimaryRelease(RunLibrary.ALBUM_ID, RunLibrary.SECOND_RELEASE_ID)), handle.albums().calls)
        // The album opens on its primary release.
        goBack()
        compose.clickText(TWELVE_DISC_ALBUM)
        compose.waitForText(SECOND_RELEASE_TRACKS.first())
    }
}
