package fm.bae.app.ui.library

import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** A field's source menu has the board's 6 dp above and below its rows, where Material's menu has 8. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidSourceFieldTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun theSourceMenuHasSixDpAboveAndBelowItsRows() {
        compose.setContent {
            TestTheme {
                AndroidSourceField("Bio", "A singer from Bergen.", "Wikipedia", expanded = true, onExpand = {}) {
                    Box(modifier = Modifier.testTag("row").size(width = 120.dp, height = 40.dp))
                }
            }
        }
        val menu = compose.onNode(isPopup()).getUnclippedBoundsInRoot()
        val row = compose.onNodeWithTag("row").getUnclippedBoundsInRoot()
        assertEquals(6f, (row.top - menu.top).value, 0.5f)
        assertEquals(52f, menu.height.value, 0.5f)
    }
}
