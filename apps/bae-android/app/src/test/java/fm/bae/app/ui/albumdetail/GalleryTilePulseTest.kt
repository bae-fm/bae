package fm.bae.app.ui.albumdetail

import android.app.Application
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LiveValue
import fm.bae.app.shots.GalleryScene
import fm.bae.app.shots.boardGallery
import fm.bae.app.shots.galleryStore
import fm.bae.app.ui.components.LoopingVectorView
import fm.bae.app.ui.components.assertNoFrameAsked
import fm.bae.app.ui.components.loopingViews
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/**
 * A downloading picture's tile pulses as an animated vector the render thread plays, and rests while animations are off.
 * The test runs under native graphics, the only mode in which a window becomes visible and tells its views they
 * are shown.
 */
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryTilePulseTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun aLoadingTilePulsesWhileAnimationsAreOn() {
        setTestAnimatorScale(1f)
        open()
        val tile = tile()
        assertTrue("the tile pulses", tile.isLooping)
        assertNoFrameAsked()

        setTestAnimatorScale(0f)
        shadowOf(Looper.getMainLooper()).idle()
        assertFalse("the tile rests while animations are off", tile.isLooping)
    }

    /** The gallery open on the front cover, with the back cover's picture never arriving. */
    private fun open() {
        compose.mainClock.autoAdvance = false
        compose.setContent {
            GalleryScene(
                store = galleryStore("Your files:front.jpg", never = setOf("Your files:back.jpg")),
                read = LiveValue.Current(boardGallery("Your files:front.jpg,back.jpg")),
                onDismiss = {},
            )
        }
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)
    }

    /** The one loading tile's view. */
    private fun tile(): LoopingVectorView =
        compose.runOnIdle {
            val tiles = loopingViews(compose.activity.findViewById(android.R.id.content))
            assertEquals("one tile loads", 1, tiles.size)
            tiles.single()
        }

    private companion object {
        const val SETTLE_MILLIS = 100L
    }
}
