package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.shots.Covers
import fm.bae.app.shots.noAlbumCallbacks
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeCoveredTracks
import uniffi.bae_bridge.BridgeTrackRun

/** The words for the tracks a Details row covers, and the album page's Details button. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class DetailsRowsTest {
    @get:Rule
    val compose = createComposeRule()

    private val context get() = ApplicationProvider.getApplicationContext<Application>()

    private fun run(
        first: Int,
        last: Int = first,
    ) = BridgeTrackRun(first.toString(), last.toString(), (last - first + 1).toUInt())

    @Test
    fun oneTrackIsNamedByItsNumber() {
        assertEquals("Track 10", context.trackRunsText(BridgeCoveredTracks.One("10")))
    }

    @Test
    fun aLongerRunNamesItsFirstAndLast() {
        assertEquals("Tracks 1 to 6", context.trackRunsText(BridgeCoveredTracks.Runs(listOf(run(1, 6)))))
    }

    @Test
    fun severalRunsAreListed() {
        assertEquals("Tracks 1, 3, and 7", context.trackRunsText(BridgeCoveredTracks.Runs(listOf(run(1), run(3), run(7)))))
    }

    @Test
    fun theDetailsButtonOpensDetails() {
        var opened = 0
        val detail = BridgeFixtures.albumDetail(BridgeFixtures.album(id = "alb-1"), listOf(BridgeFixtures.release("rel-1", "alb-1")))
        compose.setContent {
            TestTheme {
                Covers {
                    AlbumDetailPage(
                        detail = detail,
                        cover = null,
                        playback = AlbumPlaybackState(currentTrackId = null, isPlaying = false),
                        callbacks = noAlbumCallbacks.copy(onShowDetails = { opened++ }),
                        releaseDownloadControl = {},
                        gallery = { GalleryAccess(read = { null }, focus = {}) },
                        shownRating = { detail.rating },
                    )
                }
            }
        }

        compose.onNodeWithText("Details").performClick()

        assertEquals(1, opened)
    }
}
