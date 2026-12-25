package fm.bae.app.ui.library

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.ui.CalendarDay
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.tracks.TrackActions
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeHistoryPlay
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId

/** Where History's list stays when a play arrives above its first row. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], qualifiers = "w400dp-h400dp")
class AndroidHistoryPageTest {
    @get:Rule
    val compose = createComposeRule()

    private var plays by mutableStateOf((1..20).map { play("$it") })
    private val listState = LazyListState()

    @Test
    fun atItsTopHistoryShowsAPlayThatArrives() {
        showHistory()

        compose.runOnUiThread { plays = listOf(play("new")) + plays }

        compose.onNodeWithText("Title new").assertIsDisplayed()
    }

    @Test
    fun furtherDownAPlayThatArrivesLeavesTheRowsInPlace() {
        showHistory()
        compose.onNode(hasScrollToIndexAction()).performScrollToIndex(5)
        compose.waitForIdle()
        assertEquals("6" to 0, topRow())

        compose.runOnUiThread { plays = listOf(play("new")) + plays }
        compose.waitForIdle()

        assertEquals("6" to 0, topRow())
    }

    private fun showHistory() {
        val day = mutableStateOf(CalendarDay(LocalDate.ofInstant(Instant.ofEpochMilli(FakeCoreState.NOW_MS), ZONE), ZONE))
        val track =
            TrackActions(
                onPlayNext = {},
                onAddToQueue = {},
                addToPlaylist = { null },
                onCredits = {},
                onOpenAlbum = {},
                onPlayRelease = { _, _ -> },
            )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
                    HistoryPlays(plays.size, plays::getOrNull, track, day, listState)
                }
            }
        }
    }

    /** The key of the first row on screen, and how far that row has scrolled past the top. */
    private fun topRow() =
        compose.runOnUiThread {
            listState.layoutInfo.visibleItemsInfo
                .first()
                .key to listState.firstVisibleItemScrollOffset
        }

    private fun play(id: String): BridgeHistoryPlay =
        FakeCoreState
            .play(BridgeFixtures.browseTrack(id = "track-$id", title = "Title $id"))
            .copy(id = id, opensDay = false)

    private companion object {
        val ZONE: ZoneId = ZoneId.systemDefault()
    }
}
