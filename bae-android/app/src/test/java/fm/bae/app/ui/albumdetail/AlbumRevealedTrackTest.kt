package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.shots.Covers
import fm.bae.app.shots.noAlbumCallbacks
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeTrackPlace

/** The album page opens at the track its read reveals, whatever its place among the side headers and blocks above. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AlbumRevealedTrackTest {
    @get:Rule
    val compose = createComposeRule()

    private val album = BridgeFixtures.album(id = "alb-1")

    private fun showPage(revealed: BridgeTrackPlace?) {
        val tracks = (1..60).map { PreviewData.track("trk-$it", "Track number $it", it) }
        val release =
            BridgeFixtures.release(
                id = album.primaryReleaseId,
                albumId = album.id,
                trackGroups = listOf(PreviewData.trackGroup(tracks)),
            )
        val detail = BridgeFixtures.albumDetail(album, listOf(release), revealedTrack = revealed)
        compose.setContent {
            TestTheme {
                Covers {
                    AlbumDetailPage(
                        detail = detail,
                        cover = null,
                        playback = AlbumPlaybackState(currentTrackId = null, isPlaying = false),
                        callbacks = noAlbumCallbacks,
                        releaseDownloadControl = {},
                        gallery = { GalleryAccess(read = { null }, focus = {}) },
                        shownRating = { detail.rating },
                    )
                }
            }
        }
    }

    @Test
    fun aRevealedTrackIsScrolledIntoView() {
        showPage(BridgeTrackPlace(group = 0u, track = 49u))

        compose.onNodeWithText("Track number 50").assertIsDisplayed()
    }

    @Test
    fun withNoRevealedTrackThePageOpensAtItsTop() {
        showPage(null)

        compose.onNodeWithText("Track number 1").assertIsDisplayed()
    }
}
