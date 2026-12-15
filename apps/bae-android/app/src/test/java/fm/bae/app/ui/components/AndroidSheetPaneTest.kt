package fm.bae.app.ui.components

import android.app.Application
import androidx.compose.material3.Text
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertTouchHeightIsEqualTo
import androidx.compose.ui.test.assertTouchWidthIsEqualTo
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidSheetPaneTest {
    @get:Rule
    val compose =
        createComposeRule(
            effectContext =
                object : MotionDurationScale {
                    override val scaleFactor = 0f
                },
        )

    @Test
    fun aSheetWithATitleNamesItsWindowByThatTitle() {
        compose.setContent {
            TestTheme { AndroidSheet(onDismiss = {}, heading = AndroidSheetHeading(title = "Play on")) { Text("Living Room") } }
        }

        compose.onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Play on")).assertExists()
    }

    @Test
    fun theDragHandleUsesTheCenteredBarsBoundsInTheSheetWindow() {
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme { AndroidSheet(onDismiss = {}, heading = AndroidSheetHeading(title = "Play on")) { Text("Living Room") } }
        }
        compose.mainClock.advanceTimeByFrame()
        compose.waitForIdle()

        val handle =
            compose
                .onNodeWithContentDescription("Drag handle")
                .assertHasClickAction()
                .assertWidthIsEqualTo(32.dp)
                .assertHeightIsEqualTo(4.dp)
                .assertTouchWidthIsEqualTo(32.dp)
                .assertTouchHeightIsEqualTo(4.dp)
        val handleBounds = handle.getUnclippedBoundsInRoot()
        val paneBounds =
            compose
                .onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Play on"))
                .getUnclippedBoundsInRoot()
        assertEquals(
            "The handle is centered in its pane",
            ((paneBounds.left + paneBounds.right) / 2f).value,
            ((handleBounds.left + handleBounds.right) / 2f).value,
            0.5f,
        )
    }
}
