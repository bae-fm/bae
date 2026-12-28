package fm.bae.app.ui.components

import android.app.Application
import android.graphics.Color
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.core.view.drawToBitmap
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.ImageContent
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.TestImages
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import java.io.IOException

/**
 * A cover that exists but couldn't be read shows its own tile, one tap reads it
 * again, and only an album with no cover shows the no-cover glyph. The cover that
 * a catalog serves for an album the library lacks shows no failure.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ArtworkTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    private val cover = BridgeImageRef(id = "rel-1", version = "1", imageType = BridgeLibraryImageType.COVER)

    @Test
    fun aFailedReadShowsTheFailedTileAndATapReadsAgain() {
        var reads = 0
        val store =
            store {
                reads += 1
                if (reads == 1) throw IOException("download failed")
                TestImages.gradientPng(64, Color.RED, Color.RED)
            }
        // The clock stands, so that the screen read below is the same frame on every run.
        compose.mainClock.autoAdvance = false
        show(store, cover)
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)

        compose.onNodeWithContentDescription(FAILED).assertIsDisplayed().performClick()
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)

        assertEquals(2, reads)
        // The cover is flat red and stands at the screen's top left.
        val screen = compose.runOnIdle { compose.activity.findViewById<View>(android.R.id.content).drawToBitmap() }
        assertEquals(Color.RED, screen.getPixel(32, 32))
        compose.onNodeWithContentDescription(FAILED).assertDoesNotExist()
    }

    @Test
    fun bytesThatArentAnImageShowTheFailedTile() {
        show(store { "not an image".toByteArray() }, cover)

        compose.onNodeWithContentDescription(FAILED).assertIsDisplayed()
    }

    @Test
    fun anAlbumWithNoCoverShowsNoFailure() {
        show(store { error("an album with no cover reads nothing") }, cover = null)

        compose.onNodeWithContentDescription(FAILED).assertDoesNotExist()
    }

    @Test
    fun aCatalogCoverWhoseDownloadFailsShowsNoFailure() {
        var reads = 0

        showCatalogCover {
            reads += 1
            throw IOException("download failed")
        }

        assertEquals(1, reads)
        compose.onNodeWithContentDescription(FAILED).assertDoesNotExist()
    }

    @Test
    fun anAddressThatServesNoCatalogCoverShowsNoFailure() {
        var reads = 0

        showCatalogCover {
            reads += 1
            null
        }

        assertEquals(1, reads)
        compose.onNodeWithContentDescription(FAILED).assertDoesNotExist()
    }

    private fun store(read: () -> ByteArray?) = ImageStore(fetchLibraryImageBytes = { _, _ -> read() }, dispatcher = Dispatchers.Unconfined)

    private fun show(
        store: ImageStore,
        cover: BridgeImageRef?,
    ) = showOver(store) {
        Artwork(
            cover = cover,
            cornerRadius = 4.dp,
            iconPadding = 8.dp,
            modifier = Modifier.size(64.dp),
        )
    }

    private fun showCatalogCover(read: () -> ByteArray?) =
        showOver(ImageStore(fetchCatalogCoverBytes = { read() }, dispatcher = Dispatchers.Unconfined)) {
            ImageSlot(
                content = ImageContent.CatalogCover("https://example.test/cover"),
                cornerRadius = 4.dp,
                iconPadding = 8.dp,
                modifier = Modifier.size(64.dp),
            )
        }

    private fun showOver(
        store: ImageStore,
        picture: @Composable () -> Unit,
    ) {
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides store) {
                    picture()
                }
            }
        }
        compose.waitForIdle()
    }

    private companion object {
        const val FAILED = "Could not load image"

        /** Long enough for the read to land and the tap's ripple to end. */
        const val SETTLE_MILLIS = 1_000L
    }
}
