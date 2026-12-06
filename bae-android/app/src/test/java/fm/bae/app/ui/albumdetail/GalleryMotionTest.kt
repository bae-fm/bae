package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LiveValue
import fm.bae.app.shots.GalleryScene
import fm.bae.app.shots.boardGallery
import fm.bae.app.shots.galleryStore
import fm.bae.app.ui.recompositionCount
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The gallery's motions, such as a swipe down, are read where the view lays out or draws, not in composition. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryMotionTest {
    @get:Rule
    val compose = createComposeRule()

    private val outside = mutableIntStateOf(0)

    private var dismissed = 0

    private fun open() {
        compose.setContent {
            // Read here, so that a change of it recomposes: the control that shows the count sees a recomposition.
            outside.intValue
            GalleryScene(
                store = galleryStore("Your files:front.jpg"),
                read = LiveValue.Current(boardGallery("Your files:front.jpg,back.jpg")),
                onDismiss = { dismissed++ },
            )
        }
        compose.waitForIdle()
        val before = recompositionCount()
        outside.intValue++
        compose.waitForIdle()
        assertTrue("the count sees a recomposition", recompositionCount() > before)
    }

    @Test
    fun aSwipeDownFadesTheBackdropWithoutRecomposing() {
        open()
        val before = recompositionCount()

        compose.onRoot().performTouchInput { down(Offset(centerX, 200f)) }
        repeat(10) {
            compose.onRoot().performTouchInput { moveBy(Offset(0f, 20f)) }
            compose.waitForIdle()
        }
        assertEquals(before, recompositionCount())
        compose.onRoot().performTouchInput { up() }
        // The swipe went far enough to close the gallery, so every step of it reached the view.
        assertEquals(1, dismissed)
    }
}
