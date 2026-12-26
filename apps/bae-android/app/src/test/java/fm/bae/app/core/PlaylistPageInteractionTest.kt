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
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.LONG_PLAYLIST
import fm.bae.app.SHORT_PLAYLIST
import fm.bae.app.fakecore.FakePlaylistLibrary
import fm.bae.app.fakecore.PlaylistCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playlists.BridgeBesideEntry
import uniffi.bae_bridge_playlists.BridgeEntryPlace
import uniffi.bae_bridge_playlists.BridgeSharing

/**
 * The person's interactions with a playlist's page, in the app's own activity over a fake core: playing it, its
 * entries' menus and moves, and its options menu with the Edit and Delete dialogs.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class PlaylistPageInteractionTest : InteractionOnFake() {
    private companion object {
        /** Longer than any motion of a move or of the now-playing bar. */
        const val SETTLED_MS = 2_000L

        const val NEW_NAME = "Running"
    }

    private val first = twelveDiscTrack(1, 1)
    private val second = twelveDiscTrack(1, 2)
    private val third = twelveDiscTrack(1, 3)

    private val playlists get() = handle.playlists() as FakePlaylistLibrary
    private val playlistId = RunLibrary.longPlaylist().id

    private lateinit var initialPositions: List<String>

    private fun positionOf(number: Int) = initialPositions[number - 1]

    @Before
    fun openThePlaylist() {
        openLibrary()
        initialPositions = checkNotNull(playlists.entryRows(playlistId)).map { it.positionId }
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
    fun playPlaysThePlaylistFromItsFirstEntry() {
        perform(
            Interaction.PLAY_PLAYLIST,
            action = { compose.onNodeWithText("Play").performClick() },
            shows = { playingNow(first) },
        )
        assertEquals(listOf(PlaylistCall.Play(playlistId, null, false)), playlists.calls)
    }

    @Test
    fun shufflePlaysThePlaylistShuffled() {
        perform(
            Interaction.SHUFFLE_PLAYLIST,
            action = { openOptions("Shuffle") },
            shows = {
                val titles = listOf(first, second, third)
                assertTrue(titles.any { compose.onAllNodesWithText(it).fetchSemanticsNodes().size >= 2 })
            },
        )
        assertEquals(listOf(PlaylistCall.Play(playlistId, null, true)), playlists.calls)
    }

    @Test
    fun aTapOnAnEntryPlaysThePlaylistFromIt() {
        perform(
            Interaction.PLAY_PLAYLIST_ENTRY,
            action = { compose.onNodeWithText(second).performClick() },
            shows = { playingNow(second) },
        )
        assertEquals(listOf(PlaylistCall.Play(playlistId, positionOf(2), false)), playlists.calls)
    }

    @Test
    fun removeFromPlaylistTakesTheEntryOut() {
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
        assertEquals(listOf(PlaylistCall.RemoveEntry(playlistId, positionOf(2))), playlists.calls)
    }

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
    fun moveDownMovesTheEntryOnePlaceDown() {
        perform(
            Interaction.MOVE_PLAYLIST_ENTRY_DOWN,
            action = { moveAction(row = 0, label = "Move down") },
            shows = {
                assertTrue(isAbove(second, first))
                assertTrue(isAbove(first, third))
            },
        )
        assertEquals(listOf(PlaylistCall.MoveEntry(playlistId, positionOf(1), BridgeEntryPlace.Down)), playlists.calls)
    }

    @Test
    fun moveUpMovesTheEntryOnePlaceUp() {
        perform(
            Interaction.MOVE_PLAYLIST_ENTRY_UP,
            action = { moveAction(row = 2, label = "Move up") },
            shows = {
                assertTrue(isAbove(first, third))
                assertTrue(isAbove(third, second))
            },
        )
        assertEquals(listOf(PlaylistCall.MoveEntry(playlistId, positionOf(3), BridgeEntryPlace.Up)), playlists.calls)
    }

    @Test
    fun aDragMovesTheEntryToWhereItDrops() {
        val row = compose.onNodeWithText(first)
        val oneRow =
            compose
                .onNodeWithText(second)
                .fetchSemanticsNode()
                .positionInRoot.y - row.fetchSemanticsNode().positionInRoot.y

        perform(
            Interaction.DRAG_PLAYLIST_ENTRY,
            action = {
                compose.lift(row)
                compose.drag(row, oneRow)
                compose.release(row)
            },
            shows = {
                assertTrue(isAbove(second, first))
                assertTrue(isAbove(first, third))
            },
        )
        val after = BridgeEntryPlace.Beside(BridgeBesideEntry.After(positionOf(2)))
        assertEquals(listOf(PlaylistCall.MoveEntry(playlistId, positionOf(1), after)), playlists.calls)
    }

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
        assertEquals(emptyList<PlaylistCall>(), playlists.calls)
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
        assertEquals(listOf(PlaylistCall.Edit(playlistId, NEW_NAME, BridgeSharing.HOUSEHOLD)), playlists.calls)
        // The dialog opens again on what Save wrote.
        openOptions("Edit playlist…")
        compose
            .onNodeWithText("Everyone in the library sees this playlist and can play it. Only you can change it.")
            .assertIsDisplayed()
    }

    @Test
    fun aPlaylistDeletedElsewhereSaysSoOnItsEntriesAnswer() {
        playlists.deleteElsewhereAnsweringEntries(playlistId)

        compose.onNodeWithText("This playlist is not in your library anymore.").assertIsDisplayed()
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
        assertEquals(emptyList<PlaylistCall>(), playlists.calls)
    }

    @Test
    fun deleteRemovesThePlaylistAndReturnsToTheList() {
        openOptions("Delete playlist…")
        // The delete's answer waits for the test, so the page stays to be looked at.
        answers.hold("deletePlaylist")
        perform(
            Interaction.DELETE_PLAYLIST,
            action = {
                compose.onNodeWithText("Delete").performClick()
                compose.waitForIdle()
                // The reads have answered that the library holds no such playlist, and the page shows what it showed.
                compose.onNodeWithText(LONG_PLAYLIST).assertIsDisplayed()
                compose.onNodeWithText(first).assertIsDisplayed()
                compose.onNodeWithText("This playlist is not in your library anymore.").assertDoesNotExist()
                assertTrue(answers.handOnHeld("deletePlaylist"))
            },
            shows = {
                compose.onNodeWithText(LONG_PLAYLIST).assertDoesNotExist()
                compose.onNodeWithText(SHORT_PLAYLIST).assertIsDisplayed()
            },
        )
        assertEquals(listOf(PlaylistCall.Delete(playlistId)), playlists.calls)
    }
}
