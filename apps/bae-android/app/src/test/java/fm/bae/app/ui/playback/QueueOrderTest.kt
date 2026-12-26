package fm.bae.app.ui.playback

import fm.bae.app.creditLineNamed
import fm.bae.app.data.ListViewDelivery
import fm.bae.app.playback.QueueContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueLane
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

class QueueOrderTest {
    private fun entry(id: String) =
        BridgeQueueEntry(
            entryId = id,
            track =
                BridgeListedTrack(
                    trackId = "track-$id",
                    display =
                        BridgeTrackDisplay(
                            title = "Track Title",
                            artistLine = creditLineNamed("Artist Name"),
                            albumId = "album-1",
                            releaseId = "release-1",
                            albumTitle = "Album Title",
                            coverImage = null,
                        ),
                    durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 3u, seconds = 0u),
                    durationMs = 180_000uL,
                    rating = BridgeTrackRating.Hidden,
                ),
        )

    /** A queue order in which a bug fails the test. */
    private fun queueOrder() = QueueOrder { operation, error -> throw AssertionError(operation, error) }

    private fun context(
        total: Int,
        read: ListViewDelivery<BridgeQueueEntry>? = null,
    ) = QueueContext(
        kind = BridgePlaybackSourceKind.LIBRARY,
        upcomingTotal = total,
        upcoming = read,
    )

    /** The rows of [ids] as a delivery whose first row is at [from] of the tail. */
    private fun rows(
        vararg ids: String,
        from: Int = 0,
    ) = ListViewDelivery(from, ids.map(::entry))

    private fun ContextLaneOrder.shown(): List<String?> = (0 until size).map { itemAt(it)?.entryId }

    /** Place every row the sheet draws now, as the lazy list places the rows on screen. */
    private fun QueueOrder.placeRows() {
        manual.forEachIndexed { index, row -> place(row.entryId, RowPlace(BridgeQueueLane.MANUAL, index)) }
        context.shown().forEachIndexed { index, id ->
            if (id != null) place(id, RowPlace(BridgeQueueLane.CONTEXT, index))
        }
    }

    private fun QueueOrder.place(
        entryId: String,
        place: RowPlace,
    ) = placed(entryId, rowAt(place))

    /** Lift [entryId] from where the sheet draws it, with the tail's row at [topRow] the first on screen. */
    private fun QueueOrder.lift(
        entryId: String,
        topRow: Int = 0,
    ) {
        placeRows()
        lifted(entryId) { topRow }
    }

    /** A step of the drag onto the row [onto], with the rows placed where the sheet draws them now. */
    private fun QueueOrder.stepOnto(onto: String): DraggedRow? {
        placeRows()
        return step(onto)
    }

    private fun dragged(
        lane: BridgeQueueLane,
        entryId: String,
        position: Int,
    ) = DraggedRow(entryId, RowPlace(lane, position))

    @Test
    fun theLaneIsSizedToTheWholeTailAndShowsEachReadRow() {
        val lane = ContextLaneOrder()
        lane.seed(context(total = 5, read = rows("c", "d", from = 2)))
        assertEquals(listOf(null, null, "c", "d", null), lane.shown())
    }

    @Test
    fun aLiftOfARowTheSheetDoesNotDrawIsReportedAndStartsNoDrag() {
        val reported = mutableListOf<String>()
        val order = QueueOrder { operation, _ -> reported += operation }
        order.apply(emptyList(), context(total = 2, read = rows("a", "b")))

        order.lifted("a") { 0 }

        assertEquals(listOf("lift a row of the queue"), reported)
        assertNull(order.stepOnto("b"))
        assertNull(order.released())
    }

    @Test
    fun aRowKeepsCoresPlaceWhileADragsMovesShow() {
        val order = queueOrder()
        order.apply(emptyList(), context(total = 6, read = rows("a", "b", "c", "d")))
        order.lift("a")
        order.stepOnto("c")
        order.placeRows()

        assertEquals(RowPlace(BridgeQueueLane.CONTEXT, 0), order.placeOf("b"))
        assertEquals(1, order.coreIndexOf("b"))
        assertEquals(RowPlace(BridgeQueueLane.CONTEXT, 2), order.placeOf("a"))
        assertEquals(0, order.coreIndexOf("a"))
        assertEquals(3, order.coreIndexOf("d"))
    }

    @Test
    fun aSecondDragBeforeTheFirstReturnsKeepsTheFirstDragsRow() {
        val order = queueOrder()
        val value = context(total = 4, read = rows("a", "b", "c", "d"))
        order.apply(emptyList(), value)
        order.lift("a")
        order.stepOnto("c")
        // The drag takes the top row, a, so the lane keeps the row b.
        assertEquals(KeptLaneRow(index = 1, position = 0), order.context.keptRow)
        order.released()

        order.lift("b", topRow = 1)
        order.stepOnto("d")
        assertEquals(KeptLaneRow(index = 1, position = 3), order.context.keptRow)
        order.released()

        order.apply(emptyList(), value)
        order.reorderReturned(BridgeQueueLane.CONTEXT)
        assertEquals(KeptLaneRow(index = 1, position = 3), order.context.keptRow)
        order.reorderReturned(BridgeQueueLane.CONTEXT)
        assertNull(order.context.keptRow)
    }

    @Test
    fun aDragShowsItsMovesUntilItsReorderReturns() {
        val order = queueOrder()
        order.apply(emptyList(), context(total = 6, read = rows("a", "b", "c", "d")))
        order.lift("a")
        order.stepOnto("c")
        assertEquals(listOf("b", "c", "a", "d", null, null), order.context.shown())

        // The drag ends before the reorder returns: the moves stay on screen, whatever core reads.
        order.apply(emptyList(), context(total = 6, read = rows("a", "b", "c", "d")))
        assertEquals(listOf("b", "c", "a", "d", null, null), order.context.shown())
        order.released()
        order.apply(emptyList(), context(total = 6, read = rows("a", "c", "b", "d")))
        assertEquals(listOf("b", "c", "a", "d", null, null), order.context.shown())

        order.reorderReturned(BridgeQueueLane.CONTEXT)
        assertEquals(
            "the lane shows core's read once the reorder returns, without waiting for it to match",
            listOf("a", "c", "b", "d", null, null),
            order.context.shown(),
        )
        order.apply(emptyList(), context(total = 6, read = rows("b", "c", "a", "d")))
        assertEquals("nothing holds the lane now", listOf("b", "c", "a", "d", null, null), order.context.shown())
    }

    @Test
    fun aReorderThatFailsShowsTheLanesReadWhenItReturns() {
        val order = queueOrder()
        order.apply(listOf(entry("a"), entry("b"), entry("c")), null)
        order.lift("a")
        order.stepOnto("c")
        order.released()
        order.apply(listOf(entry("a"), entry("b"), entry("c")), null)
        assertEquals("the hold waits for the reorder", listOf("b", "c", "a"), order.manual.map { it.entryId })

        order.reorderReturned(BridgeQueueLane.MANUAL)
        assertEquals("a failed move never stays on screen", listOf("a", "b", "c"), order.manual.map { it.entryId })
    }

    @Test
    fun anEarlierDragsReturnLeavesALaterDragsHold() {
        val order = queueOrder()
        order.apply(listOf(entry("a"), entry("b"), entry("c")), null)
        order.lift("a")
        order.stepOnto("b")
        order.released()
        order.lift("c")
        order.stepOnto("a")
        order.released()
        order.apply(listOf(entry("a"), entry("b"), entry("c")), null)

        order.reorderReturned(BridgeQueueLane.MANUAL)
        assertEquals("the second reorder has not returned yet", listOf("b", "c", "a"), order.manual.map { it.entryId })
        order.reorderReturned(BridgeQueueLane.MANUAL)
        assertEquals(listOf("a", "b", "c"), order.manual.map { it.entryId })
    }

    @Test
    fun aReturnDuringAnotherDragWaitsForTheDragToEnd() {
        val order = queueOrder()
        order.apply(listOf(entry("a"), entry("b")), context(total = 2, read = rows("x", "y")))
        order.lift("a")
        order.stepOnto("b")
        order.released()
        order.lift("x")
        order.stepOnto("y")
        order.reorderReturned(BridgeQueueLane.MANUAL)
        order.apply(listOf(entry("b"), entry("a"), entry("c")), context(total = 2, read = rows("x", "y")))
        assertEquals("a drag in progress keeps every lane as it is", listOf("b", "a"), order.manual.map { it.entryId })
        assertEquals(listOf("y", "x"), order.context.shown())

        order.released()
        assertEquals(listOf("b", "a", "c"), order.manual.map { it.entryId })
        assertEquals("the context lane's reorder has not returned yet", listOf("y", "x"), order.context.shown())
    }

    @Test
    fun eachReadOfTheTailShowsTheRowsItReadAndNoMore() {
        val order = queueOrder()
        order.apply(emptyList(), context(total = 4, read = rows("a", "b")))
        order.apply(emptyList(), context(total = 4, read = rows("c", "d", from = 2)))
        assertEquals("a scroll shows the rows it read", listOf(null, null, "c", "d"), order.context.shown())

        order.apply(emptyList(), context(total = 3, read = rows("b", "d")))
        assertEquals(listOf("b", "d", null), order.context.shown())
    }

    @Test
    fun aHoldOverOneLaneLeavesTheOtherFollowingCore() {
        val order = queueOrder()
        order.apply(listOf(entry("m")), context(total = 2, read = rows("a", "b")))
        order.lift("a")
        order.stepOnto("b")
        order.released()
        order.apply(listOf(entry("n")), context(total = 2, read = rows("a", "b")))
        assertEquals(listOf("n"), order.manual.map { it.entryId })
        assertEquals("the context lane keeps its moves", listOf("b", "a"), order.context.shown())
    }

    @Test
    fun aStepMovesTheDraggedRowWithinItsLane() {
        val order = queueOrder()
        order.apply(
            listOf(entry("m"), entry("n")),
            context(total = 4, read = rows("a", "b", "c")),
        )
        order.lift("m")
        assertEquals(dragged(BridgeQueueLane.MANUAL, "m", 1), order.stepOnto("n"))
        assertEquals(listOf("n", "m"), order.manual.map { it.entryId })
        assertNull("a step onto a row of the other lane moves nothing", order.stepOnto("a"))
        order.released()

        order.lift("a")
        assertEquals(dragged(BridgeQueueLane.CONTEXT, "a", 1), order.stepOnto("b"))
        assertEquals(listOf("b", "a", "c", null), order.context.shown())
        assertNull("a step onto a section header moves nothing", order.stepOnto("ctxhdr"))
    }

    @Test
    fun aDropNamesTheEntriesBesideTheDraggedRow() {
        val order = queueOrder()
        order.apply(listOf(entry("a"), entry("b"), entry("c"), entry("d"), entry("e")), null)
        order.lift("d")
        order.stepOnto("b")

        assertEquals(LaneDrop("d", BridgeQueueLane.MANUAL, above = "a", below = "b"), order.released())
    }

    @Test
    fun aDropNextToAnUnreadRowNamesTheReadOne() {
        val order = queueOrder()
        order.apply(emptyList(), context(total = 4, read = rows("a", "b", "c")))
        order.lift("a")
        order.stepOnto("c")
        assertEquals(listOf("b", "c", "a", null), order.context.shown())

        assertEquals(LaneDrop("a", BridgeQueueLane.CONTEXT, above = "c", below = null), order.released())
    }

    @Test
    fun aDragSendsCoreOneReorderAtItsReleaseHoldingTheLaneThroughIt() {
        val order = queueOrder()
        order.apply(listOf(entry("m"), entry("n"), entry("o"), entry("p")), context(total = 0))
        // The held row passes "n" then "o": the rows move on screen, and nothing is sent.
        order.lift("m")
        order.stepOnto("n")
        order.stepOnto("o")
        assertEquals(listOf("n", "o", "m", "p"), order.manual.map { it.entryId })
        order.apply(listOf(entry("m"), entry("n"), entry("o"), entry("p")), context(total = 0))

        assertEquals(
            "one reorder, for where the row now sits",
            LaneDrop("m", BridgeQueueLane.MANUAL, above = "o", below = "p"),
            order.released(),
        )
        assertEquals("the moves stay until the reorder returns", listOf("n", "o", "m", "p"), order.manual.map { it.entryId })
        assertNull("a release sends once", order.released())
        order.apply(listOf(entry("n"), entry("o"), entry("m"), entry("p")), context(total = 0))
        order.reorderReturned(BridgeQueueLane.MANUAL)
        assertEquals(listOf("n", "o", "m", "p"), order.manual.map { it.entryId })
    }

    @Test
    fun aLiftKeepsTheTopRowUntilItsReleaseShowsCoresRead() {
        val order = queueOrder()
        order.apply(emptyList(), context(total = 2, read = rows("a", "b")))
        order.lift("b")
        order.apply(emptyList(), context(total = 3, read = rows("c", "a", "b")))
        assertEquals("a value waits for the release", listOf("a", "b"), order.context.shown())
        assertEquals(KeptLaneRow(index = 0, position = 0), order.context.keptRow)

        assertNull(order.released())
        assertNull(order.context.keptRow)
        assertEquals(listOf("c", "a", "b"), order.context.shown())
    }

    @Test
    fun aDragThatMovedNothingSendsNothing() {
        val order = queueOrder()
        order.apply(listOf(entry("m"), entry("n")), context(total = 0))
        order.lift("m")
        assertNull("a step onto a section header moves nothing", order.stepOnto("uphdr"))
        assertNull(order.released())
    }
}
