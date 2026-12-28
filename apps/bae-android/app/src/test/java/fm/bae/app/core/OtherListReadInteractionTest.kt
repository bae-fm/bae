package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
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
    fun anotherListsRowsShowAFailedReadWhoseRetryReadsAgain() {
        openLibrary()
        compose.chooseView("Albums", "Artists")
        val artists = checkNotNull((compose.activity.application as ManyArtistsApp).artists)

        compose.runOnIdle {
            artists.views.single().deliver(
                BridgeAlbumsListView(0uL, BridgeAlbumsListRows.Albums(emptyList()), emptyList(), emptyList(), 0L),
            )
        }

        compose.waitForText("Could not read your library")
        assertEquals(1, ShadowLog.getLogsForTag("bae.BugReports").size)

        compose.clickText("Retry")
        compose.onNodeWithText("Artist 0200").assertIsDisplayed()
    }
}
