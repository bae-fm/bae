package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LiveValue
import fm.bae.app.shots.GalleryScene
import fm.bae.app.shots.boardGallery
import fm.bae.app.shots.galleryStore
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeCoverKey

/** A tap that falls off the pictures closes the gallery; a tap on a thumbnail or on the picture does not. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryDismissTest {
    @get:Rule
    val compose = createComposeRule()

    private var dismissed = 0
    private val focused = mutableListOf<BridgeCoverKey>()

    private fun open() {
        compose.setContent {
            GalleryScene(
                store = galleryStore("Your files:front.jpg"),
                read = LiveValue.Current(boardGallery()),
                onDismiss = { dismissed++ },
                onFocus = { focused += it },
            )
        }
        compose.waitForIdle()
    }

    @Test
    fun aTapOnTheEmptyStageClosesTheGallery() {
        open()

        // The top left of the stage, above the picture and away from Close.
        compose.onRoot().performTouchInput { click(Offset(8f, 8f)) }

        assertEquals(1, dismissed)
    }

    @Test
    fun aSwipeToTheNextPictureTellsCoreToShowIt() {
        open()

        compose.onRoot().performTouchInput { swipeLeft() }
        compose.waitForIdle()

        assertEquals(listOf<BridgeCoverKey>(BridgeCoverKey.File("Your files:back.jpg")), focused)
    }

    @Test
    fun aTapOnAThumbnailClosesNothing() {
        open()

        compose.onNodeWithContentDescription("back.jpg").performClick()

        assertEquals(0, dismissed)
    }

    @Test
    fun aTapOnTheCloseButtonClosesTheGalleryOnce() {
        open()

        compose.onNodeWithContentDescription("Close").performClick()

        assertEquals(1, dismissed)
    }
}
