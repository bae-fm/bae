package fm.bae.app.ui.playback

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.creditLineText
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeDurationClock
import uniffi.bae_bridge.BridgeListedTrack
import uniffi.bae_bridge.BridgeQueueEntry
import uniffi.bae_bridge.BridgeTrackDisplay
import uniffi.bae_bridge.BridgeTrackRating

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidQueueRowTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun compilationCreditsHaveSeparateLines() {
        val item =
            BridgeQueueEntry(
                entryId = "entry",
                track =
                    BridgeListedTrack(
                        trackId = "track",
                        display =
                            BridgeTrackDisplay(
                                title = "Track Title",
                                artistLine = creditLineNamed("Track Artist"),
                                albumId = "album-1",
                                releaseId = "release-1",
                                albumTitle = "Compilation Album",
                                coverImage = null,
                            ),
                        durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 3u, seconds = 0u),
                        rating = BridgeTrackRating.Hidden,
                    ),
            )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
                    AndroidQueueRow(
                        title = item.track.display.title,
                        artist = LocalContext.current.creditLineText(item.track.display.artistLine),
                        cover = item.track.display.coverImage,
                        album = item.track.display.albumTitle,
                        duration = "3:00",
                    )
                }
            }
        }
        val title = compose.onNodeWithText("Track Title", useUnmergedTree = true)
        val artist = compose.onNodeWithText("Track Artist", useUnmergedTree = true)
        val album = compose.onNodeWithText("Compilation Album", useUnmergedTree = true)
        title.assertIsDisplayed()
        artist.assertIsDisplayed()
        album.assertIsDisplayed()
        assertTrue(title.fetchSemanticsNode().boundsInRoot.bottom <= artist.fetchSemanticsNode().boundsInRoot.top)
        assertTrue(artist.fetchSemanticsNode().boundsInRoot.bottom <= album.fetchSemanticsNode().boundsInRoot.top)
    }

    @Test
    fun dragHandleIsAnImageOfItsOwnNamedDragToReorder() {
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
                    AndroidQueueRow(title = "Track Title", artist = "Track Artist", cover = null, album = "Album")
                }
            }
        }
        val handle = compose.onAllNodesWithContentDescription("Drag to reorder")
        // One node holds the name: the handle, as an image. The clickable row does not merge it into its own.
        handle.assertCountEquals(1)
        compose
            .onNodeWithContentDescription("Drag to reorder")
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image))
    }
}
