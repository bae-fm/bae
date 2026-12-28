package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeAlbumsListView

/** A list whose read answers another list's rows, in the app's own activity over a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = ManyArtistsApp::class, qualifiers = "w411dp-h914dp")
class OtherListReadInteractionTest : InteractionOnFake() {
    @Test
    fun aListThatFailedOnAnotherListsRowsReadsAgainWhenThePersonComesBack() {
        openLibrary()
        compose.chooseView("Albums", "Artists")
        val artists = checkNotNull((compose.activity.application as ManyArtistsApp).artists)

        compose.runOnIdle {
            artists.views.single().deliver(
                BridgeAlbumsListView(0uL, BridgeAlbumsListRows.Albums(emptyList()), emptyList(), emptyList(), 0L),
            )
        }

        compose.waitForIdle()
        compose.onNodeWithText("Could not read your library").assertIsDisplayed()
        compose.onNodeWithText("Retry").assertDoesNotExist()
        assertEquals(1, ShadowLog.getLogsForTag("bae.BugReports").size)
        compose.chooseView("Artists", "Albums")

        perform(Interaction.RETURN_TO_FAILED_LIST, { compose.chooseView("Albums", "Artists") }) {
            compose.onNodeWithText("Artist 0200").assertIsDisplayed()
            compose.onNodeWithText("Could not read your library").assertDoesNotExist()
            assertEquals(listOf(true, false), artists.views.map { it.cancelled })
            assertEquals(listOf(true, false), artists.counts.map { it.cancelled })
        }
    }
}
