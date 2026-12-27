package fm.bae.app.ui.albumpage

import android.app.Application
import android.net.Uri
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTouchHeightIsEqualTo
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.shots.noDetailsOpens
import fm.bae.app.shots.releaseDetails
import fm.bae.app.shots.shotWording
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The notice that Discogs' terms require, at the end of the album page's details. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class AndroidDiscogsDataNoticeTest {
    @get:Rule
    val compose = createComposeRule()

    /** The Discogs catalog link's own address, as for a release read from Discogs. */
    private val discogsPage: Uri = Uri.parse("https://example.com/discogs")

    @Test
    fun theNoticeIsTheLastLineUnderTheLinks() {
        show(discogsPage)

        val lastLink = compose.onNodeWithText("Discogs").getBoundsInRoot()
        assertTrue(notice().getBoundsInRoot().top >= lastLink.bottom)
        notice()
            .assert(SemanticsMatcher("is a link") { node -> node.config.any { it.key.name == "IsLink" } })
            .assertTouchHeightIsEqualTo(48.dp)
    }

    @Test
    fun aReleaseWithNoPageHasNoNotice() {
        show(page = null)

        compose.onAllNodesWithText(NOTICE).assertCountEquals(0)
    }

    private fun notice(): SemanticsNodeInteraction = compose.onNodeWithText(NOTICE)

    private fun show(page: Uri?) {
        val details = releaseDetails()
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                AndroidReleaseDetails(
                    details = details.copy(head = details.head.copy(discogsPage = page)),
                    positionColumnWidth = 40.dp,
                    opens = noDetailsOpens,
                    wording = shotWording,
                )
            }
        }
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)
    }

    private companion object {
        const val NOTICE = "Data provided by Discogs."
        const val SETTLE_MILLIS = 100L
    }
}
