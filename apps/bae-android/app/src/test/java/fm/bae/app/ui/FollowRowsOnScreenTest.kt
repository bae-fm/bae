package fm.bae.app.ui

import android.app.Application
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.TopRowMovedBy
import fm.bae.app.data.unreadList
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** A list that scrolls while rows arrive above the ones on screen. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "w411dp-h914dp")
class FollowRowsOnScreenTest {
    @get:Rule
    val compose = createComposeRule()

    private var state by mutableStateOf(LazyListState())
    private var rows by mutableStateOf(emptyList<String>())
    private val list = unreadList()
    private var movedBy by mutableStateOf(TopRowMovedBy(list, 0))

    @Test
    fun aFlingGoesOnAsARowArrivesAbove() {
        flingsPastArrivals(1)
    }

    // More rows than the list finds its top row past by its key.
    @Test
    fun aFlingGoesOnAsThreeHundredRowsArriveAbove() {
        flingsPastArrivals(300)
    }

    @Test
    fun aDragKeepsItsRowsAsARowArrivesAbove() {
        showRows()

        fun drag(arrival: () -> Unit): List<Pair<String, Int>> {
            startAtRow(10)
            val list = compose.onNode(hasScrollToIndexAction())
            list.performTouchInput {
                down(center)
                moveBy(Offset(0f, -100f))
            }
            compose.mainClock.advanceTimeByFrame()
            compose.runOnUiThread(arrival)
            return List(3) {
                list.performTouchInput { moveBy(Offset(0f, -30f)) }
                compose.mainClock.advanceTimeByFrame()
                compose.runOnUiThread(::topRow)
            }.also { list.performTouchInput { cancel() } }
        }

        val alone = drag {}

        assertEquals(alone, drag { arrive(1) })
    }

    private fun flingsPastArrivals(arrivals: Int) {
        showRows()

        fun fling(arrival: () -> Unit): List<Pair<String, Int>> {
            startAtRow(10)
            return compose.framesOfAFling(state, arrival, ::topRow)
        }

        val alone = fling {}

        assertEquals(alone, fling { arrive(arrivals) })
    }

    /** Shows five hundred rows, with the row [row] on top. */
    private fun startAtRow(row: Int) {
        compose.runOnUiThread {
            rows = List(500) { "Row $it" }
            // A state of its own, since one keeps the part of a pixel that its last scroll left over.
            state = LazyListState(firstVisibleItemIndex = row)
        }
        compose.waitForIdle()
        repeat(2) { compose.mainClock.advanceTimeByFrame() }
        compose.waitForIdle()
    }

    /** [count] rows arrive above the others, and core moves the kept row with them. */
    private fun arrive(count: Int) {
        rows = List(count) { "Added $it" } + rows
        movedBy = TopRowMovedBy(list, count)
    }

    /** The first row on screen, and how far it has scrolled past the top. */
    private fun topRow(): Pair<String, Int> =
        state.layoutInfo.visibleItemsInfo
            .first()
            .key as String to state.firstVisibleItemScrollOffset

    private fun showRows() {
        // The clock moves only as the test advances it, so each frame of the two scrolls is at the same time.
        compose.mainClock.autoAdvance = false
        compose.setContent {
            val followed = remember { RowsFollowed() }
            LazyColumn(state = state, modifier = Modifier.fillMaxSize().then(followed.modifier)) {
                items(rows.size, key = { rows[it] }) { Text(rows[it], modifier = Modifier.height(50.dp)) }
            }
            FollowRowsOnScreen(
                listState = state,
                followed = followed,
                topRowMovedBy = { movedBy },
                position = { it.index },
                item = { it },
                report = { _, _ -> },
            )
        }
    }
}
