package fm.bae.app.ui.components

import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** A section's heading keeps See all whole however long its title and count are. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "de-w360dp-h640dp")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SearchSectionTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun aLongHeadingLeavesSeeAllItsWidth() {
        compose.setContent {
            TestTheme {
                Column(Modifier.width(360.dp)) {
                    AndroidSearchSection(title = "Alben", count = { 3 }, onSeeAll = {})
                    AndroidSearchSection(
                        title = "Orchestrierung und Arrangement",
                        count = { 41 },
                        inLibrary = { 24 },
                        onSeeAll = {},
                    )
                }
            }
        }

        val links = compose.onAllNodesWithText("Alle anzeigen")
        val beside = links[0].getUnclippedBoundsInRoot()
        val afterLongWords = links[1].getUnclippedBoundsInRoot()
        assertEquals(beside.width, afterLongWords.width)
        assertEquals(beside.height, afterLongWords.height)
        assertEquals(beside.right, afterLongWords.right)
    }
}
