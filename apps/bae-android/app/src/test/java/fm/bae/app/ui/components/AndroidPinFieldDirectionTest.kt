package fm.bae.app.ui.components

import android.app.Application
import android.graphics.Bitmap
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.core.view.drawToBitmap
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Wider than the boxes. */
private val FIELD_WIDTH = 320.dp
private const val SETTLE_MILLIS = 1_000L

/** A number reads from left to right in Arabic and Hebrew too. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class AndroidPinFieldDirectionTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    /** The boxes as a group start at the right there, where the sheet's text does. */
    @Test
    fun aPinReadsLeftToRightInARightToLeftLayout() {
        var rightToLeft by mutableStateOf(true)
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                if (rightToLeft) {
                    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                        AndroidPinField(4, "1234", {}, Modifier.width(FIELD_WIDTH))
                    }
                } else {
                    // At its own width, at the right of the same width.
                    AndroidPinField(
                        4,
                        "1234",
                        {},
                        Modifier.width(FIELD_WIDTH).wrapContentWidth(Alignment.End).width(IntrinsicSize.Max),
                    )
                }
            }
        }
        val mirrored = picture()
        rightToLeft = false
        val expected = picture()

        assertTrue(mirrored.sameAs(expected))
    }

    private fun picture(): Bitmap {
        // The wait hands a change of direction to the recomposer, and the clock's step draws it.
        compose.waitForIdle()
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)
        return compose.runOnIdle { compose.activity.findViewById<View>(android.R.id.content).drawToBitmap() }
    }
}
