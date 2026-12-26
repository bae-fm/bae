package fm.bae.app.playback

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.plainCreditText
import fm.bae.app.session.PlaybackService
import fm.bae.app.ui.playback.QueueOrder
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackContext
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class QueueUpcomingWindowTest {
    @Test
    fun theListOpensOnlyWhileTheScreenShowsItAndReadsWhereItIsScrolled() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        assertEquals("nothing reads the tail while no screen shows it", emptyList<Boolean>(), feed.opened)
        assertNull(itemAt(player, 0))

        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals(listOf(false), feed.opened)
            assertEquals(
                500,
                player.queue.value.context
                    ?.upcomingTotal,
            )
            assertNotNull(itemAt(player, 0))
            assertNull("the player does not read rows far down until the screen shows one", itemAt(player, 300))

            player.upcoming.show(BridgeRowsOnScreen(300uL, 309uL, keepsTopRow = true), drawn = null)
            shadowOf(Looper.getMainLooper()).idle()
            assertNotNull("the player reads around the rows on screen", itemAt(player, 300))
        }
        assertEquals(
            "closing the screen closes the list",
            0,
            player.queue.value.context
                ?.upcomingTotal,
        )
    }

    @Test
    fun anOrderOpenedWhileRowsAreOnScreenIsToldOfThem() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            val shown = BridgeRowsOnScreen(100uL, 109uL, keepsTopRow = true)
            player.upcoming.show(shown, drawn = null)

            player.onQueueValue(queueValue(shuffled = true))
            shadowOf(Looper.getMainLooper()).idle()

            assertEquals(listOf(shown, shown), feed.told)
        }
    }

    @Test
    fun aContextThatComesBackIsToldTheRowsStillOnScreen() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            val shown = BridgeRowsOnScreen(100uL, 109uL, keepsTopRow = true)
            player.upcoming.show(shown, drawn = null)

            player.onQueueValue(queueWithNoContext())
            player.onQueueValue(queueValue(shuffled = false))
            shadowOf(Looper.getMainLooper()).idle()

            // The screen reports nothing again, since the rows it shows are at the same positions.
            assertEquals(listOf(shown, shown), feed.told)
        }
    }

    @Test
    fun aSheetThatSkipsTheValueThatMovedTheTopRowStillFindsTheMove() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            val rows = (0 until 500).map { upcomingEntry("e$it") }
            player.upcoming.show(BridgeRowsOnScreen(100uL, 109uL, keepsTopRow = true), drawn = null)
            val order = QueueOrder { operation, error -> throw AssertionError(operation, error) }
            order.apply(emptyList(), player.queue.value.context)
            val drawn = order.context.topRowMovedBy

            feed.show(rows, topRowMovedBy = 200)
            shadowOf(Looper.getMainLooper()).idle()
            feed.show(rows, topRowMovedBy = 5)
            shadowOf(Looper.getMainLooper()).idle()
            feed.show(rows)
            shadowOf(Looper.getMainLooper()).idle()

            // The lanes take only the latest value, as when a drag ends.
            order.apply(emptyList(), player.queue.value.context)

            assertEquals(205, order.context.topRowMovedBy?.since(drawn))
        }
    }

    @Test
    fun aMoveAboveTheListsFirstRowStopsAtTheFirstRow() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            player.upcoming.show(BridgeRowsOnScreen(2uL, 11uL, keepsTopRow = true), drawn = null)
            val drawn = player.upcoming.topRowMovedBy
            feed.show((0 until 495).map { upcomingEntry("e$it") }, topRowMovedBy = -5)
            shadowOf(Looper.getMainLooper()).idle()

            // The screen scrolled near the top before it drew the value that says five rows went above the kept row.
            player.upcoming.show(BridgeRowsOnScreen(3uL, 12uL, keepsTopRow = true), drawn)

            assertEquals(BridgeRowsOnScreen(0uL, 7uL, keepsTopRow = true), feed.told.last())
        }
    }

    @Test
    fun rowsDrawnFromAnOlderValueAreToldAtTheirPlacesInTheNewest() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            player.upcoming.show(BridgeRowsOnScreen(100uL, 109uL, keepsTopRow = true), drawn = null)
            val drawn = player.upcoming.topRowMovedBy
            feed.show((0 until 700).map { upcomingEntry("e$it") }, topRowMovedBy = 200)
            shadowOf(Looper.getMainLooper()).idle()

            player.upcoming.show(BridgeRowsOnScreen(90uL, 99uL, keepsTopRow = true), drawn)

            assertEquals(BridgeRowsOnScreen(290uL, 299uL, keepsTopRow = true), feed.told.last())
        }
    }

    @Test
    fun theListsCountAndRowsAreCoresAtEachDelivery() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals("e0", itemAt(player, 0))

            feed.show((0 until 300).map { upcomingEntry("f$it") })
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals("f0", itemAt(player, 0))
            assertEquals(
                300,
                player.queue.value.context
                    ?.upcomingTotal,
            )
            assertEquals("a change opens no list", listOf(false), feed.opened)
        }
    }

    @Test
    fun aQueueWithNoContextEndsTheListAndEmptiesTheLane() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 5)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()

            player.onQueueValue(queueWithNoContext())
            assertNull(player.queue.value.context)

            player.onQueueValue(queueValue(shuffled = false))
            feed.show(listOf(upcomingEntry("n0")))
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals("a new context opens the list again", listOf(false, false), feed.opened)
            assertEquals("n0", itemAt(player, 0))
        }
    }

    @Test
    fun aShuffleFlipOpensTheListInTheOtherOrder() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 5)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()

            player.onQueueValue(queueValue(shuffled = true))
            shadowOf(Looper.getMainLooper()).idle()

            assertEquals(listOf(false, true), feed.opened)
            assertTrue(player.queue.value.shuffled)
        }
    }

    @Test
    fun aShuffleFlipKeepsTheOldOrdersRowsUntilTheNewOrderAnswers() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 5)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()

            feed.holdNewReads = true
            player.onQueueValue(queueValue(shuffled = true))
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals(listOf(false, true), feed.opened)
            assertEquals(
                "the old order's rows stay until the read for the new order returns its rows",
                "e0",
                itemAt(player, 0),
            )
            assertEquals(
                5,
                player.queue.value.context
                    ?.upcomingTotal,
            )

            feed.show((0 until 3).map { upcomingEntry("s$it") })
            feed.answerHeld()
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals(
                "the new order's rows replace the old ones once its read returns them",
                "s0",
                itemAt(player, 0),
            )
            assertEquals(
                3,
                player.queue.value.context
                    ?.upcomingTotal,
            )
        }
    }

    @Test
    fun aFailedUpcomingReadSaysWhyAndRetryOpensItAgain() {
        val feed = UpcomingFeed()
        val player = playing(feed, total = 500)
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()

            val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "database is locked")
            feed.fail(failure)
            shadowOf(Looper.getMainLooper()).idle()
            assertEquals(failure, player.upcoming.failure.value)

            val opened = feed.opened.size
            player.upcoming.retry()
            shadowOf(Looper.getMainLooper()).idle()
            assertNull(player.upcoming.failure.value)
            assertEquals("Retry opens the list again", opened + 1, feed.opened.size)
        }
    }

    /** A player playing a context whose upcoming list shows [total] rows. */
    private fun playing(
        feed: UpcomingFeed,
        total: Int,
    ): BaeCorePlayer {
        val player =
            BaeCorePlayer(
                applicationLooper = Looper.getMainLooper(),
                appHandle = FakeAppHandle(),
                system =
                    PlaybackSystem(
                        RuntimeEnvironment.getApplication(),
                        AudioFocus(
                            RuntimeEnvironment.getApplication(),
                        ),
                        PlaybackService::class.java,
                        {
                            false
                        },
                    ),
                scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
                queueUpcomingSource = feed.source,
                creditLineText = ::plainCreditText,
            )
        player.onQueueValue(queueValue(shuffled = false))
        feed.show((0 until total).map { upcomingEntry("e$it") })
        shadowOf(Looper.getMainLooper()).idle()
        return player
    }

    private fun queueWithNoContext() =
        queueSnapshot(
            manual = emptyList(),
            context = null,
            shuffled = false,
            hasNext = false,
            hasPrevious = false,
            upNextCount = 0u,
            isEmpty = true,
        )

    private fun queueValue(shuffled: Boolean) =
        queueSnapshot(
            manual = emptyList(),
            context = context(),
            shuffled = shuffled,
            hasNext = true,
            hasPrevious = false,
            upNextCount = 0u,
            isEmpty = false,
        )

    private fun itemAt(
        player: BaeCorePlayer,
        index: Int,
    ): String? =
        player.queue.value.context
            ?.itemAt(index)
            ?.entryId

    private fun context() =
        BridgePlaybackContext(
            kind = BridgePlaybackSourceKind.LIBRARY,
            sourceTitle = null,
        )
}
