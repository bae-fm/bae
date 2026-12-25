package fm.bae.app.ui.components

import android.app.Application
import android.view.View
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import builds.shots.ElementList
import builds.shots.ReadingOrder
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.shots.InertTrackCommands
import fm.bae.app.shots.settleInBaeLook
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(BaeRobolectricTestRunner::class)
// In legacy graphics, Compose lists no node below the root for TalkBack, so the order read is the order of composition.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], application = Application::class)
class AndroidTrackRowTest {
    @get:Rule
    val compose = createComposeRule()

    private val albumPage =
        TrackRowData(
            title = "Low Tide Hours",
            line = null,
            duration = "5:03",
            lead = TrackLead.Position("4", 40.dp),
            mark = TrackMark.PLAYING,
        )

    private val listed =
        TrackRowData(
            title = "Track Title",
            line = "Track Artist, Compilation Album",
            duration = "3:00",
            listing = TrackListing(cover = null),
        )

    private fun menu(onPlay: (() -> Unit)? = {}) =
        TrackMenuActions(
            onPlay = onPlay,
            commands = InertTrackCommands(offersAddToPlaylist = false),
        )

    @Test
    fun currentTrackLeadIsAnImageOfItsOwnInTheClickableRow() {
        compose.setContent { TestTheme { AndroidTrackRow(albumPage, menu(), onClick = {}) } }
        // One node holds the name: the lead, as an image. The clickable row does not merge it into its own.
        compose.onAllNodesWithContentDescription("Now playing").assertCountEquals(1)
        compose
            .onNodeWithContentDescription("Now playing")
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image))
    }

    @Test
    fun currentTrackLeadIsReadAfterTheAlbumTitleAboveTheRow() {
        val screenOrder =
            compose.settleInBaeLook {
                TestTheme {
                    Column {
                        Text("Album title")
                        AndroidTrackRow(albumPage, menu(), onClick = {})
                    }
                }
            }
        val root = compose.onRoot().fetchSemanticsNode()
        val elements =
            ElementList
                .of(
                    "android.test.track-row",
                    root,
                    embedded = emptyList(),
                    unmerged = compose.onRoot(useUnmergedTree = true).fetchSemanticsNode(),
                    reading = ReadingOrder.of(root.root as View, screenOrder),
                ).getJSONArray("elements")
        val labels = (0 until elements.length()).map { elements.getJSONObject(it).optString("label") }

        // The lead's traversal index puts it first in its row, not ahead of the page above the row.
        assertEquals(
            listOf("Album title", "Now playing", "Low Tide Hours", "5:03"),
            labels.filter {
                it in
                    setOf("Album title", "Now playing", "Low Tide Hours", "5:03")
            },
        )
    }

    @Test
    fun aListedRowShowsTheCreditLineAndAlbumJoinedOnOneLineUnderTheTitle() {
        compose.setContent {
            TestTheme { CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) { AndroidTrackRow(listed, menu()) } }
        }
        val title = compose.onNodeWithText("Track Title", useUnmergedTree = true)
        val line = compose.onNodeWithText("Track Artist, Compilation Album", useUnmergedTree = true)
        title.assertIsDisplayed()
        line.assertIsDisplayed()
        assertTrue(title.fetchSemanticsNode().boundsInRoot.bottom <= line.fetchSemanticsNode().boundsInRoot.top)
    }

    @Test
    fun aLongPressOpensTheMenuWithPlayThenTheSharedItemsAndGoToAlbum() {
        compose.setContent { TestTheme { AndroidTrackRow(albumPage, menu(), onClick = {}) } }
        compose.onNodeWithText("Low Tide Hours").performTouchInput { longClick() }
        listOf("Play", "Play next", "Add to queue", "Credits", "Go to album").forEach {
            compose.onNodeWithText(it).assertIsDisplayed()
        }
    }

    @Test
    fun aTapDoesNotOpenTheMenu() {
        var taps = 0
        compose.setContent { TestTheme { AndroidTrackRow(albumPage, menu(), onClick = { taps++ }) } }
        compose.onNodeWithText("Low Tide Hours").performClick()
        compose.onAllNodesWithText("Play next").assertCountEquals(0)
        assertEquals(1, taps)
    }

    @Test
    fun aRowHasNoOptionsButtonAndNoDragHandle() {
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
                    AndroidTrackRow(listed, menu(), onClick = {}, reorderable = true)
                }
            }
        }
        compose.onAllNodesWithContentDescription("Options for Track Title").assertCountEquals(0)
        compose.onAllNodesWithContentDescription("Drag to reorder").assertCountEquals(0)
    }

    @Test
    fun aRowWithNoMenuOpensNoMenuOnALongPress() {
        compose.setContent { TestTheme { AndroidTrackRow(albumPage, menu = null) } }
        compose.onNodeWithText("Low Tide Hours").performTouchInput { longClick() }
        compose.onAllNodesWithText("Play next").assertCountEquals(0)
    }

    @Test
    fun theMenuIsOfferedToScreenReadersOnTheRow() {
        compose.setContent { TestTheme { AndroidTrackRow(albumPage, menu(), onClick = {}) } }
        val labels =
            compose
                .onNodeWithText("Low Tide Hours", useUnmergedTree = false)
                .fetchSemanticsNode()
                .config[SemanticsActions.CustomActions]
                .map { it.label }
        assertEquals(listOf("Play", "Play next", "Add to queue", "Credits", "Go to album"), labels)
    }
}
