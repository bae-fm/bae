package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.LocalBugReports
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.answer
import fm.bae.app.openTestLibrary
import fm.bae.app.playback.FakeAppHandle
import fm.bae.app.playback.FakeDetailRead
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.albumdetail.DetailsOpens
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeEntryPlace
import uniffi.bae_bridge.BridgePlayOutcome
import uniffi.bae_bridge.BridgePlaylistDetail
import uniffi.bae_bridge.BridgePlaylistDetailSnapshot
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge.PlaylistDetailSubscription

/** A playlist's page plays the playlist, or one of its entries, through the session. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class PlaylistScreenTest {
    @get:Rule
    val compose = createComposeRule()

    private data class Played(
        val playlistId: String,
        val startPositionId: String?,
        val shuffle: Boolean,
    )

    private class PlayingHandle(
        private val detail: BridgePlaylistDetail,
    ) : FakeAppHandle() {
        val played = mutableListOf<Played>()
        val removed = mutableListOf<String>()
        val moved = mutableListOf<Pair<String, BridgeEntryPlace>>()

        override fun subscribePlaylistDetail(): PlaylistDetailSubscription {
            val read = FakeDetailRead<String, BridgePlaylistDetail> { id -> detail.takeIf { it.summary.id == id } }
            return object : PlaylistDetailSubscription(NoHandle) {
                override fun setId(id: String) = read.setId(id)

                override suspend fun next(): BridgePlaylistDetailSnapshot =
                    read.next().let { (id, value) -> BridgePlaylistDetailSnapshot(id, value) }

                override suspend fun cancel() = read.cancel()

                override fun close() = read.cancel()
            }
        }

        override suspend fun movePlaylistEntry(
            playlist: String,
            position: String,
            place: BridgeEntryPlace,
        ) {
            moved += position to place
        }

        override suspend fun removePlaylistEntry(
            playlist: String,
            position: String,
        ) {
            removed += "$playlist/$position"
        }

        override suspend fun playPlaylist(
            playlistId: String,
            startPositionId: String?,
            shuffle: Boolean,
        ): BridgePlayOutcome {
            played += Played(playlistId, startPositionId, shuffle)
            return BridgePlayOutcome.Playing
        }
    }

    private val detail =
        BridgeFixtures.playlistDetail(
            BridgeFixtures.playlistSummary(id = "playlist-1", name = "Late night"),
            entries =
                listOf(
                    BridgeFixtures.playlistEntry("position-1", "Two Lamps above Brindle Cut", canMoveDown = true),
                    BridgeFixtures.playlistEntry("position-2", "Footpath past the Tile Kiln", canMoveUp = true),
                ),
        )
    private val handle = PlayingHandle(detail)

    private fun showPage() {
        val session = openTestLibrary(handle)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalImageStore provides ImageStore.unresolved(),
                    LocalBugReports provides session.bugs,
                ) {
                    PlaylistScreen(
                        session = session,
                        playlistId = detail.summary.id,
                        onBack = {},
                        backLabel = "Back to library",
                        opens = DetailsOpens(person = {}, work = {}, catalog = {}),
                    )
                }
            }
        }
        compose.waitForIdle()
        assertEquals(detail, session.libraryQueries.playlist.state.value.answer)
    }

    @Test
    fun playStartsTheListFromItsFirstEntry() {
        showPage()
        compose.onNodeWithText("Play").performClick()
        compose.waitUntil(HANG_GUARD_MS) { handle.played.isNotEmpty() }

        assertEquals(listOf(Played("playlist-1", null, false)), handle.played)
    }

    @Test
    fun shuffleStartsTheListShuffled() {
        showPage()
        compose.onNodeWithContentDescription("Playlist options").performClick()
        compose.onNodeWithText("Shuffle").performClick()
        compose.waitUntil(HANG_GUARD_MS) { handle.played.isNotEmpty() }

        assertEquals(listOf(Played("playlist-1", null, true)), handle.played)
    }

    @Test
    fun tappingAnEntryPlaysFromItInOrder() {
        showPage()
        compose.onNodeWithText("Footpath past the Tile Kiln").performClick()
        compose.waitUntil(HANG_GUARD_MS) { handle.played.isNotEmpty() }

        assertEquals(listOf(Played("playlist-1", "position-2", false)), handle.played)
    }

    @Test
    fun anEntrysMenuRemovesItFromThePlaylist() {
        showPage()
        compose.onNodeWithContentDescription("Options for Footpath past the Tile Kiln").performClick()
        compose.onNodeWithText("Remove from playlist").performClick()
        compose.waitUntil(HANG_GUARD_MS) { handle.removed.isNotEmpty() }

        assertEquals(listOf("playlist-1/position-2"), handle.removed)
    }

    @Test
    fun anEntrysMenuOpensItsCreditsSheet() {
        showPage()
        compose.onNodeWithContentDescription("Options for Footpath past the Tile Kiln").performClick()
        compose.onNodeWithText("Credits").performClick()
        compose.waitForIdle()

        // The entry's row and the sheet's heading both name the track.
        compose.onAllNodesWithText("Footpath past the Tile Kiln").assertCountEquals(2)
    }

    private fun moveActions(row: Int): List<String> =
        compose
            .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.CustomActions))[row]
            .fetchSemanticsNode()
            .config[SemanticsActions.CustomActions]
            .map { it.label }

    @Test
    fun aScreenReaderMovesAnEntryDownAndUp() {
        showPage()
        assertEquals(listOf("Move down"), moveActions(0))
        assertEquals(listOf("Move up"), moveActions(1))

        val down =
            compose
                .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.CustomActions))[0]
                .fetchSemanticsNode()
                .config[SemanticsActions.CustomActions]
                .single()
        compose.runOnUiThread { down.action() }
        compose.waitUntil(HANG_GUARD_MS) { handle.moved.isNotEmpty() }

        assertEquals(listOf("position-1" to BridgeEntryPlace.Down), handle.moved)
    }
}
