package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person opens the album of twelve discs from its card in the library, and its detail shows its tracks. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumDetailOpensTest : InteractionOnFake() {
    @Test
    fun theDetailShowsTheAlbumsTracks() {
        openLibrary()

        perform(
            Interaction.OPEN_ALBUM_DETAIL,
            action = { compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick() },
            shows = { compose.onNodeWithText("$TWELVE_DISC_ALBUM Track 1-01").assertIsDisplayed() },
        )
    }
}
