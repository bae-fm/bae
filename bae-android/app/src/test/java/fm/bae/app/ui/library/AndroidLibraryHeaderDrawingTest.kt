package fm.bae.app.ui.library

import android.app.Application
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.core.view.drawToBitmap
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import kotlin.math.roundToInt

/** The heading draws the view's name, which no text component draws for it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class AndroidLibraryHeaderDrawingTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun theFullHeadingDrawsTheViewsName() = assertNameDrawn(collapse = 0f)

    @Test
    fun theSlimBarDrawsTheViewsName() = assertNameDrawn(collapse = 1f)

    private fun assertNameDrawn(collapse: Float) {
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                AndroidLibraryHeader(
                    state = LibraryBrowserState(),
                    collapse = { collapse },
                    onShuffleLibrary = {},
                    onLibraries = {},
                    syncActivity = {},
                    person = {},
                )
            }
        }
        compose.mainClock.advanceTimeByFrame()
        val name = compose.onNodeWithText("Albums", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val screen = compose.runOnIdle { compose.activity.findViewById<View>(android.R.id.content).drawToBitmap() }
        val colours =
            (name.left.roundToInt() until name.right.roundToInt())
                .flatMap { x ->
                    (name.top.roundToInt() until name.bottom.roundToInt()).map { y -> screen.getPixel(x, y) }
                }.toSet()

        assertTrue("the name's place is one flat colour", colours.size > 1)
    }
}
