package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.LONG_PLAYLIST
import fm.bae.app.SHORT_PLAYLIST
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with a playlist's page, in the app's own activity over the real core: playing it, its
 * entries' menus and moves, and its options menu with the Edit and Delete dialogs.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class PlaylistPageInteractionTest : InteractionOnCore() {
    private companion object {
        /** Longer than any motion of a move or of the now-playing bar. */
        const val SETTLED_MS = 2_000L

        const val NEW_NAME = "Running"
    }

    private val first = twelveDiscTrack(1, 1)
    private val second = twelveDiscTrack(1, 2)
    private val third = twelveDiscTrack(1, 3)

    @Before
    fun openThePlaylist() {
        openLibrary()
        chooseFromPersonMenu("Playlists")
        compose.onNodeWithText(LONG_PLAYLIST).performClick()
        compose.waitForIdle()
    }

    private fun openOptions(item: String) {
        compose.onNodeWithContentDescription("Playlist options").performClick()
        compose.onNodeWithText(item).performClick()
    }

    /**
     * The track [title]'s row is nearer the top of the window than the row of [other]. The clock stops and draws a
     * fixed time first, so the rows are where the last move put them and not where an animation passed.
     */
    private fun isAbove(
        title: String,
        other: String,
    ): Boolean {
        compose.mainClock.autoAdvance = false
        try {
            compose.mainClock.advanceTimeBy(SETTLED_MS)
            return compose
                .onNodeWithText(title)
                .fetchSemanticsNode()
                .positionInRoot.y <
                compose
                    .onNodeWithText(other)
                    .fetchSemanticsNode()
                    .positionInRoot.y
        } finally {
            compose.mainClock.autoAdvance = true
        }
    }

    private fun playingNow(title: String) {
        // The row and the now-playing bar both name the track that plays.
        assertTrue(compose.onAllNodesWithText(title).fetchSemanticsNodes().size >= 2)
    }

    @Test
    fun playPlaysThePlaylistFromItsFirstEntry() =
        perform(
            Interaction.PLAY_PLAYLIST,
            action = { compose.onNodeWithText("Play").performClick() },
            shows = { playingNow(first) },
        )

    @Test
    fun shufflePlaysThePlaylistShuffled() =
        perform(
            Interaction.SHUFFLE_PLAYLIST,
            action = { openOptions("Shuffle") },
            shows = {
                val titles = listOf(first, second, third)
                assertTrue(titles.any { compose.onAllNodesWithText(it).fetchSemanticsNodes().size >= 2 })
            },
        )

    @Test
    fun aTapOnAnEntryPlaysThePlaylistFromIt() =
        perform(
            Interaction.PLAY_PLAYLIST_ENTRY,
            action = { compose.onNodeWithText(second).performClick() },
            shows = { playingNow(second) },
        )

    @Test
    fun removeFromPlaylistTakesTheEntryOut() =
        perform(
            Interaction.REMOVE_PLAYLIST_ENTRY,
            action = {
                compose.onNodeWithText(second).performTouchInput { longClick() }
                compose.onNodeWithText("Remove from playlist").performClick()
            },
            shows = {
                compose.onNodeWithText(second).assertDoesNotExist()
                compose.onNodeWithText(first).assertIsDisplayed()
                compose.onNodeWithText(third).assertIsDisplayed()
            },
        )

    private fun moveAction(
        row: Int,
        label: String,
    ) {
        val action =
            compose
                .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.CustomActions))[row]
                .fetchSemanticsNode()
                .config[SemanticsActions.CustomActions]
                .single { it.label == label }
        compose.runOnUiThread { action.action() }
    }

    @Test
    fun moveDownMovesTheEntryOnePlaceDown() =
        perform(
            Interaction.MOVE_PLAYLIST_ENTRY_DOWN,
            action = { moveAction(row = 0, label = "Move down") },
            shows = {
                assertTrue(isAbove(second, first))
                assertTrue(isAbove(first, third))
            },
        )

    @Test
    fun moveUpMovesTheEntryOnePlaceUp() =
        perform(
            Interaction.MOVE_PLAYLIST_ENTRY_UP,
            action = { moveAction(row = 2, label = "Move up") },
            shows = {
                assertTrue(isAbove(first, third))
                assertTrue(isAbove(third, second))
            },
        )

    private fun replaceName(name: String) {
        compose.onNode(hasSetTextAction()).performTextReplacement(name)
        compose.waitForIdle()
    }

    @Test
    fun editPlaylistStartsOnItsNameAndWhoSeesIt() =
        perform(
            Interaction.OPEN_EDIT_PLAYLIST,
            action = { openOptions("Edit playlist…") },
            shows = {
                compose.onNodeWithText("Edit playlist").assertIsDisplayed()
                compose.onNode(hasSetTextAction() and hasText(LONG_PLAYLIST)).assertIsDisplayed()
                compose.onNodeWithText("Only you see this playlist.").assertIsDisplayed()
            },
        )

    @Test
    fun cancelLeavesThePlaylistAsItWas() {
        openOptions("Edit playlist…")
        replaceName(NEW_NAME)
        perform(
            Interaction.CANCEL_EDIT_PLAYLIST,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = {
                compose.onNodeWithText("Save").assertDoesNotExist()
                compose.onNodeWithText(NEW_NAME).assertDoesNotExist()
                compose.onAllNodesWithText(LONG_PLAYLIST).onFirst().assertIsDisplayed()
            },
        )
    }

    @Test
    fun saveWritesTheNewNameAndWhoSeesIt() {
        openOptions("Edit playlist…")
        replaceName(NEW_NAME)
        compose.clickText("Everyone")
        perform(
            Interaction.SAVE_PLAYLIST_EDIT,
            action = { compose.onNodeWithText("Save").performClick() },
            shows = {
                compose.onNodeWithText("Save").assertDoesNotExist()
                compose.onAllNodesWithText(NEW_NAME).onFirst().assertIsDisplayed()
                compose.onNodeWithText(LONG_PLAYLIST).assertDoesNotExist()
            },
        )
        // The dialog opens again on what Save wrote.
        openOptions("Edit playlist…")
        compose
            .onNodeWithText("Everyone in the library sees this playlist and can play it. Only you can change it.")
            .assertIsDisplayed()
    }

    @Test
    fun deletePlaylistAsksFirst() =
        perform(
            Interaction.ASK_DELETE_PLAYLIST,
            action = { openOptions("Delete playlist…") },
            shows = {
                compose.onNodeWithText("Delete $LONG_PLAYLIST?").assertIsDisplayed()
                compose
                    .onNodeWithText("bae will delete this playlist from every device. Its tracks stay in the library.")
                    .assertIsDisplayed()
            },
        )

    @Test
    fun cancelKeepsThePlaylist() {
        openOptions("Delete playlist…")
        perform(
            Interaction.CANCEL_DELETE_PLAYLIST,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = {
                compose.onNodeWithText("Delete $LONG_PLAYLIST?").assertDoesNotExist()
                compose.onNodeWithText(first).assertIsDisplayed()
            },
        )
    }

    @Test
    fun deleteRemovesThePlaylistAndReturnsToTheList() {
        openOptions("Delete playlist…")
        perform(
            Interaction.DELETE_PLAYLIST,
            action = { compose.onNodeWithText("Delete").performClick() },
            shows = {
                compose.onNodeWithText(LONG_PLAYLIST).assertDoesNotExist()
                compose.onNodeWithText(SHORT_PLAYLIST).assertIsDisplayed()
            },
        )
    }
}
