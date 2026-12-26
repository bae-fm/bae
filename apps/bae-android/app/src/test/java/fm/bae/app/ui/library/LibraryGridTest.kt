package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.data.ImageStore
import fm.bae.app.data.ListReads
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.OpenList
import fm.bae.app.data.TopRowMovedBy
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.MainScope
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

// A phone's size, so the grid lays out two columns and composes every card.
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "w411dp-h914dp")
class LibraryGridTest {
    @get:Rule
    val compose = createComposeRule()

    private val rows =
        listOf(
            BridgeAlbumAppearance(
                album = PreviewData.album(id = "alb-0", title = "Solo Album", year = 1971),
                primaryReleaseUnplayable = true,
                displayArtistLine = null,
            ),
            BridgeAlbumAppearance(
                album = PreviewData.album(id = "alb-1", title = "Shared Album", year = 1974),
                primaryReleaseUnplayable = false,
                displayArtistLine = creditLineNamed("Other Artist"),
            ),
            BridgeAlbumAppearance(
                album = PreviewData.album(id = "alb-2", title = "Undated Album", year = null),
                primaryReleaseUnplayable = false,
                displayArtistLine = creditLineNamed("Other Artist"),
            ),
        )

    private val flatRows = rows.map { it.copy(displayArtistLine = it.album.artistLine) }

    private fun showGrid(
        layout: AlbumGridLayout,
        rows: List<BridgeAlbumAppearance>,
        onSelectAlbum: (String) -> Unit = {},
    ) {
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
                    AndroidAlbumGrid(
                        count = rows.size,
                        layout = layout,
                        rowAt = rows::getOrNull,
                        sectionAt = { index -> (layout as? AlbumGridLayout.Grouped)?.sectionOf(index) },
                        gridState = LazyGridState(),
                        topRowMovedBy = { null },
                        onRowsOnScreen = { _, _ -> },
                        onSelectAlbum = onSelectAlbum,
                        onSelectArtist = {},
                    )
                }
            }
        }
    }

    @Test
    fun aGroupOpensWithItsArtistAndItsCardsGiveTheYearAndOtherCredits() {
        showGrid(
            layout =
                AlbumGridLayout.Grouped(
                    listOf(
                        BridgeLibraryBrowseSection(
                            "artist-a",
                            "Group Artist",
                            null,
                            0uL,
                            3uL,
                            List(3) { false },
                        ),
                    ),
                ),
            rows = rows,
        )

        compose.onNodeWithText("3 albums").assertDoesNotExist()
        compose.onNodeWithText("1971").assertExists()
        compose.onNodeWithText("1974 · with Other Artist").assertExists()
        compose.onNodeWithText("with Other Artist").assertExists()
        compose.onNodeWithText("Group Artist").assertExists()
    }

    @Test
    fun theFlatGridGivesEachAlbumsArtists() {
        showGrid(AlbumGridLayout.Flat, flatRows)

        compose.onAllNodesWithText("Artist Name").assertCountEquals(rows.size)
        compose.onNodeWithText("1974 · with Other Artist").assertDoesNotExist()
    }

    @Test
    fun anUnplayableAlbumNamesItsStateAndStillOpensItsPage() {
        var opened: String? = null
        showGrid(AlbumGridLayout.Flat, flatRows, onSelectAlbum = { opened = it })

        val unplayable = compose.onNodeWithText("Solo Album")
        val playable = compose.onNodeWithText("Shared Album")
        assertEquals("Not on this device", unplayable.fetchSemanticsNode().config[SemanticsProperties.StateDescription])
        assertNull(playable.fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription))
        unplayable.performClick()
        assertEquals("alb-0", opened)
    }

    @Test
    fun anAlbumThatArrivesAboveKeepsTheTopLineInPlace() {
        var albums by mutableStateOf(numbered("Album", 40))
        val gridState = LazyGridState()
        showChangingGrid(gridState, { AlbumGridLayout.Flat }) { albums }
        scrollIntoTheLine(10)
        val offset = gridState.firstVisibleItemScrollOffset
        val before = boundsOf("Album 010")

        compose.runOnUiThread { albums = numbered("Added", 3) + albums }
        settle()

        assertEquals(offset, gridState.firstVisibleItemScrollOffset)
        assertEquals(before.top, boundsOf("Album 010").top)
        assertNotEquals("three albums above move it across", before.left, boundsOf("Album 010").left)
    }

    // One album stands under both artists, so the grid tells its two cards apart.
    @Test
    fun anAlbumThatArrivesAboveInAGroupedGridKeepsTheTopLineInPlace() {
        val shared = album("Shared Album")
        var first by mutableStateOf(listOf(shared) + numbered("First", 9))
        var second by mutableStateOf(numbered("Second", 39).toMutableList().apply { add(20, shared) }.toList())
        val gridState = LazyGridState()
        showChangingGrid(gridState, { grouped(FIRST_ARTIST to first, SECOND_ARTIST to second) }) { first + second }
        // The first artist's heading and ten cards, then the second's heading, come before the second's cards.
        scrollIntoTheLine(32)
        val offset = gridState.firstVisibleItemScrollOffset
        val before = boundsOf("Shared Album")

        compose.runOnUiThread {
            first = listOf(album("Added First")) + first
            second = numbered("Added Second", 3) + second
        }
        settle()

        assertEquals(offset, gridState.firstVisibleItemScrollOffset)
        assertEquals(before.top, boundsOf("Shared Album").top)
        assertNotEquals("three albums above move it across", before.left, boundsOf("Shared Album").left)
    }

    // An album under a later artist moves the headings after it, below the screen.
    @Test
    fun aFlingGoesOnAsAnAlbumArrivesUnderALaterArtist() {
        val first = numbered("First", 200)
        var second by mutableStateOf(numbered("Second", 10))
        val third = numbered("Third", 10)
        val gridState = LazyGridState()
        showChangingGrid(
            gridState,
            { grouped(FIRST_ARTIST to first, SECOND_ARTIST to second, THIRD_ARTIST to third) },
        ) { first + second + third }

        fun flingFromTheStart(arrival: () -> Unit): Pair<Int, Int> {
            scrollIntoTheLine(3)
            compose.onNode(hasScrollToIndexAction()).performTouchInput { swipeUp() }
            compose.mainClock.advanceTimeBy(INTO_THE_FLING_MILLIS)
            compose.runOnUiThread(arrival)
            compose.waitForIdle()
            compose.mainClock.advanceTimeBy(FLING_END_MILLIS)
            compose.waitForIdle()
            return gridState.firstVisibleItemIndex to gridState.firstVisibleItemScrollOffset
        }

        val alone = flingFromTheStart {}
        val withAnArrival = flingFromTheStart { second = numbered("Added", 1) + second }

        assertEquals(alone, withAnArrival)
    }

    // The headings are read apart from the rows, so they can answer before the view's move or after it.
    @Test
    fun aMoveOfTheKeptRowKeepsItsLineAsTheHeadingsAnswerAfterIt() {
        movesTheKeptRowBelowNewArtists(headingsFirst = false)
    }

    @Test
    fun aMoveOfTheKeptRowKeepsItsLineAsTheHeadingsAnswerBeforeIt() {
        movesTheKeptRowBelowNewArtists(headingsFirst = true)
    }

    // So many artists that the grid cannot find the card by its name near where it was.
    private fun movesTheKeptRowBelowNewArtists(headingsFirst: Boolean) {
        val first = numbered("First", 10)
        val second = numbered("Second", 40)
        val added = numbered("Added", 300)
        var albums by mutableStateOf(first + second)
        var groups by mutableStateOf(grouped(FIRST_ARTIST to first, SECOND_ARTIST to second))
        var headings by mutableStateOf(groups)
        // The list whose moves of the kept row the grid follows. Its reads never start.
        val list =
            OpenList(
                MainScope(),
                ListReads<BridgeAlbumAppearance>(view = { _, _ -> error("not read") }, count = { error("not read") }),
                onChange = {},
                onFailure = {},
            )
        var movedBy by mutableStateOf(TopRowMovedBy(list, 0))
        var onScreen: BridgeRowsOnScreen? = null
        val gridState = LazyGridState()
        showChangingGrid(
            gridState,
            layout = { headings },
            sectionAt = { groups.sectionOf(it) },
            topRowMovedBy = { movedBy },
            onRowsOnScreen = { rows, _ -> onScreen = rows },
        ) { albums }
        scrollIntoTheLine(32)
        val offset = gridState.firstVisibleItemScrollOffset
        val top = boundsOf("Second 020").top
        val reported = checkNotNull(onScreen)
        assertEquals(30uL to true, reported.first to reported.keepsTopRow)

        val artists = added.map { it.album.title to listOf(it) }.toTypedArray()
        val newGroups = grouped(*artists, FIRST_ARTIST to first, SECOND_ARTIST to second)
        val viewAnswers = {
            albums = added + albums
            groups = newGroups
            movedBy = TopRowMovedBy(list, added.size)
        }
        val headingsAnswer = { headings = newGroups }
        for (answers in if (headingsFirst) listOf(headingsAnswer, viewAnswers) else listOf(viewAnswers, headingsAnswer)) {
            compose.runOnUiThread(answers)
            settle()
            assertEquals(offset, gridState.firstVisibleItemScrollOffset)
            assertEquals(top, boundsOf("Second 020").top)
        }
        assertEquals(330uL, onScreen.first)
    }

    // The grid follows a heading on top by its key, away from the row kept below it.
    @Test
    fun theKeptLineStaysAsTheHeadingOnTopMovesBeforeTheRows() {
        val first = numbered("First", 10)
        val second = numbered("Second", 40)
        var headings by mutableStateOf(grouped(FIRST_ARTIST to first, SECOND_ARTIST to second))
        val gridState = LazyGridState()
        showChangingGrid(gridState, { headings }) { first + second }
        // The later artist's heading comes after the first artist's heading and albums.
        scrollIntoTheLine(11)
        assertEquals(11, gridState.firstVisibleItemIndex)
        val top = boundsOf("Second 000").top

        compose.runOnUiThread { headings = grouped(FIRST_ARTIST to first.drop(4), SECOND_ARTIST to second) }
        settle()

        assertEquals(top, boundsOf("Second 000").top)
    }

    // A new first artist's heading is above the old first one, which a grid keeps by its name.
    @Test
    fun atItsTopTheGroupedGridShowsAnArtistThatArrivesFirst() {
        val first = numbered("First", 10)
        var added by mutableStateOf(emptyList<BridgeAlbumAppearance>())
        val gridState = LazyGridState()
        showChangingGrid(
            gridState,
            layout = {
                if (added.isEmpty()) grouped(FIRST_ARTIST to first) else grouped(ADDED_ARTIST to added, FIRST_ARTIST to first)
            },
        ) { added + first }

        compose.runOnUiThread { added = numbered("Added", 1) }
        settle()

        assertEquals(0, gridState.firstVisibleItemIndex)
        compose.onNodeWithText("Added 000").assertIsDisplayed()
    }

    @Test
    fun atItsTopTheGridShowsAnAlbumThatArrives() {
        var albums by mutableStateOf(numbered("Album", 40))
        val gridState = LazyGridState()
        showChangingGrid(gridState, { AlbumGridLayout.Flat }) { albums }
        val first = boundsOf("Album 000")

        compose.runOnUiThread { albums = numbered("Added", 1) + albums }
        settle()

        assertEquals(first, boundsOf("Added 000"))
    }

    private fun showChangingGrid(
        gridState: LazyGridState,
        layout: () -> AlbumGridLayout,
        sectionAt: (Int) -> String? = { index -> (layout() as? AlbumGridLayout.Grouped)?.sectionOf(index) },
        topRowMovedBy: () -> TopRowMovedBy? = { null },
        onRowsOnScreen: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit = { _, _ -> },
        rows: () -> List<BridgeAlbumAppearance>,
    ) {
        // The clock moves only as the test advances it, so the layout it reads is the same on every run.
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
                    AndroidAlbumGrid(
                        count = rows().size,
                        layout = layout(),
                        rowAt = { rows().getOrNull(it) },
                        sectionAt = sectionAt,
                        gridState = gridState,
                        topRowMovedBy = topRowMovedBy,
                        onRowsOnScreen = onRowsOnScreen,
                        onSelectAlbum = {},
                        onSelectArtist = {},
                    )
                }
            }
        }
    }

    /** Scrolls to the line of the grid's item [item], and part of the way into it. */
    private fun scrollIntoTheLine(item: Int) {
        compose.onNode(hasScrollToIndexAction()).performScrollToIndex(item)
        settle()
        compose.onNode(hasScrollToIndexAction()).performSemanticsAction(SemanticsActions.ScrollBy) { it(0f, INTO_THE_LINE) }
        settle()
    }

    /** Runs the frames that draw a change and end its scroll, with the clock held but for them. */
    private fun settle() {
        // The first wait hands the writes to Compose, and the second lets the window finish the frames' layout.
        compose.waitForIdle()
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)
        compose.waitForIdle()
    }

    private fun boundsOf(title: String) = compose.onNodeWithText(title).getUnclippedBoundsInRoot()

    private fun album(title: String) =
        BridgeAlbumAppearance(
            album = PreviewData.album(id = title, title = title),
            primaryReleaseUnplayable = false,
            displayArtistLine = null,
        )

    private fun numbered(
        name: String,
        count: Int,
    ) = (0 until count).map { album("$name %03d".format(it)) }

    /** The layout of a grid that has each of [artists]' albums under a heading of its own, in their order. */
    private fun grouped(vararg artists: Pair<String, List<BridgeAlbumAppearance>>): AlbumGridLayout.Grouped {
        var position = 0
        return AlbumGridLayout.Grouped(
            artists.map { (name, albums) ->
                BridgeLibraryBrowseSection(
                    name,
                    name,
                    null,
                    position.toULong(),
                    albums.size.toULong(),
                    List(albums.size) { false },
                ).also { position += albums.size }
            },
        )
    }

    /** The artist whose albums the position [index] is among. */
    private fun AlbumGridLayout.Grouped.sectionOf(index: Int) = sections.last { it.firstPosition.toInt() <= index }.id

    private companion object {
        const val INTO_THE_LINE = 20f
        const val SETTLE_MILLIS = 1_000L

        /** A few frames of a fling, which goes on for longer. */
        const val INTO_THE_FLING_MILLIS = 100L

        /** Longer than the fling of one swipe. */
        const val FLING_END_MILLIS = 5_000L
        const val FIRST_ARTIST = "Earlier Artist"
        const val SECOND_ARTIST = "Later Artist"
        const val ADDED_ARTIST = "New Artist"
        const val THIRD_ARTIST = "Last Artist"
    }
}
