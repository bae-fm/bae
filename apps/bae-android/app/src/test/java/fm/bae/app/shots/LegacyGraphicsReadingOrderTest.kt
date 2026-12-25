package fm.bae.app.shots

import android.app.Application
import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import builds.shots.ReadingOrder
import fm.bae.app.BaeRobolectricTestRunner
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** A reading order read without the native graphics that Compose needs to list its nodes. */
@RunWith(BaeRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.LEGACY)
@Config(sdk = [35], application = Application::class)
class LegacyGraphicsReadingOrderTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aReadingOrderWithNoNodesNamesTheGraphicsItNeeds() {
        compose.settleInBaeLook { Box(Modifier.size(40.dp).testTag("box")) }
        val view = compose.onRoot().fetchSemanticsNode().root as View

        val thrown = assertThrows(IllegalStateException::class.java) { ReadingOrder.of(view, screen = null) }

        assertTrue(thrown.message, thrown.message!!.contains("@GraphicsMode(GraphicsMode.Mode.NATIVE)"))
    }
}
