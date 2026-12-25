package fm.bae.app.ui.components

import android.app.Application
import androidx.compose.material3.Text
import androidx.compose.ui.test.junit4.v2.createComposeRule
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.shots.labelsInReadingOrder
import fm.bae.app.shots.settleInBaeLook
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(BaeRobolectricTestRunner::class)
// In legacy graphics, Compose lists no node below the root for TalkBack, so the order read is the order of composition.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], application = Application::class)
class AndroidRowReadingOrderTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aRowsTrailingButtonIsReadAfterItsTitleAndTheLineUnderIt() {
        val screenOrder =
            compose.settleInBaeLook {
                TestTheme {
                    AndroidRow(title = "Role", subtitle = "Member") {
                        AndroidButton(kind = ButtonKind.TEXT, onClick = {}) { Text("Make admin") }
                    }
                }
            }
        val labels = compose.labelsInReadingOrder(screenOrder)

        assertEquals(listOf("Role", "Member", "Make admin"), labels)
    }
}
