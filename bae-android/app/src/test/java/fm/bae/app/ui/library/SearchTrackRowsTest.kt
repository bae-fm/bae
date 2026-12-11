package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.data.LocalImageStore
import fm.bae.app.openTestLibrary
import fm.bae.app.playback.FakeAppHandle
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.navigation.CatalogOpens
import fm.bae.app.ui.navigation.LocalCatalogOpens
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Search's tracks draw the track row: a tap or Go to album opens the album at the track's release. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class SearchTrackRowsTest {
    @get:Rule
    val compose = createComposeRule()

    private val opened = mutableListOf<Triple<String, String?, String?>>()

    private fun showResults() {
        val handle =
            FakeAppHandle(
                searchResults = {
                    val track = BridgeFixtures.trackSearchResult(id = "trk-1", releaseId = "rel-7", albumId = "alb-3")
                    BridgeFixtures.searchResults(tracks = listOf(track))
                },
            )
        val session = openTestLibrary(handle)
        val opens = CatalogOpens(album = { opened += Triple(it.albumId, it.initialReleaseId, it.initialTrackId) }, work = {}, person = {})
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides session.imageStore, LocalCatalogOpens provides opens) {
                    SearchResultsScreen(
                        session = session,
                        query = "track",
                        onSelectAlbum = {},
                        onSelectArtist = {},
                        onSelectComposer = {},
                        onSelectWork = {},
                    )
                }
            }
        }
        compose.waitUntil(HANG_GUARD_MS) { compose.onAllNodesWithText("Track Title").fetchSemanticsNodes().isNotEmpty() }
    }

    @Test
    fun aTapOpensTheTracksAlbumAtItsReleaseAndTheTrack() {
        showResults()
        compose.onNodeWithText("Track Title").performClick()

        assertEquals(listOf(Triple("alb-3", "rel-7", "trk-1")), opened)
    }

    @Test
    fun theMenuOffersGoToAlbumAndPlayAndOpensTheSameAlbum() {
        showResults()
        compose.onNodeWithText("Track Title").performTouchInput { longClick() }
        compose.onNodeWithText("Play").assertExists()
        compose.onNodeWithText("Go to album").performClick()

        assertEquals(listOf(Triple("alb-3", "rel-7", "trk-1")), opened)
    }
}
