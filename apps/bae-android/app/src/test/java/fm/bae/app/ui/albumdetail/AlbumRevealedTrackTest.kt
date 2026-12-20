package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.shots.Covers
import fm.bae.app.shots.detailsRead
import fm.bae.app.shots.noAlbumCallbacks
import fm.bae.app.shots.noDetailsOpens
import fm.bae.app.shots.storageRead
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeRevealedTrackPlace

/** The album page opens at the track item its read reveals, below the blocks above the track list. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AlbumRevealedTrackTest {
    @get:Rule
    val compose = createComposeRule()

    private val album = BridgeFixtures.album(id = "alb-1")

    private fun showPage(revealed: BridgeRevealedTrackPlace?) {
        val tracks = (1..60).map { PreviewData.track("trk-$it", "Track number $it", it) }
        val release = BridgeFixtures.release(id = album.primaryReleaseId, albumId = album.id)
        val detail =
            BridgeFixtures.albumDetail(
                album,
                listOf(release),
                trackGroups = listOf(PreviewData.trackGroup(tracks)),
                revealedPlace = revealed,
            )
        compose.setContent {
            TestTheme {
                Covers {
                    AlbumDetailPage(
                        detail = detail,
                        cover = null,
                        callbacks = noAlbumCallbacks,
                        storage = storageRead(BridgeFixtures.releaseStorage()),
                        releaseDownloadControl = {},
                        gallery = { GalleryAccess(read = { null }, focus = {}) },
                        shownRating = { detail.rating },
                        details = detailsRead(null),
                        detailsOpens = noDetailsOpens,
                    )
                }
            }
        }
    }

    @Test
    fun aRevealedTrackIsScrolledIntoView() {
        // Track 50 is the 50th of one group of 60, whose second column starts at track 31.
        showPage(BridgeRevealedTrackPlace(itemIndex = 49u, group = 0u, column = 1u, row = 19u))

        compose.onNodeWithText("Track number 50").assertIsDisplayed()
    }

    @Test
    fun withNoRevealedTrackThePageOpensAtItsTop() {
        showPage(null)

        compose.onNodeWithText("Track number 1").assertIsDisplayed()
    }
}
