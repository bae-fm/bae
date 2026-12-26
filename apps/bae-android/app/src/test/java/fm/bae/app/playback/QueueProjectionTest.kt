package fm.bae.app.playback

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.data.ListViewDelivery
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.plainCreditText
import fm.bae.app.session.PlaybackService
import fm.bae.app.testCoverRef
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackContext
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/**
 * The two-lane queue projection ([BaeCorePlayer.onQueueValue] → [BaeCorePlayer.queue]).
 * A queue value carries a manual lane ("Up next") and an optional
 * context lane (what the queue plays from), whose tracks the upcoming read
 * brings. The projection keeps the two apart, passing each lane's
 * [BridgeQueueEntry]s through, and carries the context's source kind and
 * shuffle flag so the UI can label and mark the section.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class QueueProjectionTest {
    // A fixed clock (3:00) the projection copies straight through — its value is
    // never asserted, only that the entry's clock reaches the projected item.
    // Built in-process, never via the `bridgeClock` FFI, which the unit test's
    // fake handle never loads.
    private val sampleClock = BridgeDurationClock(negative = false, hours = null, minutes = 3u, seconds = 0u)

    private fun entry(
        id: String,
        coverImage: BridgeImageRef? = testCoverRef("cover-$id"),
    ) = BridgeQueueEntry(
        entryId = "entry-$id",
        track =
            BridgeListedTrack(
                trackId = "track-$id",
                display =
                    BridgeTrackDisplay(
                        title = "Title $id",
                        artistLine = creditLineNamed("Artist Name"),
                        albumId = "album-1",
                        releaseId = "release-1",
                        albumTitle = "Album Title",
                        coverImage = coverImage,
                    ),
                durationClock = sampleClock,
                durationMs = 180_000uL,
                rating = BridgeTrackRating.Hidden,
            ),
    )

    @Test
    fun manualLaneProjectsEntriesInOrder() {
        val player = player()

        player.onQueueValue(
            queueSnapshot(
                manual = listOf(entry("a"), entry("b")),
                context = null,
                shuffled = false,
                hasNext = true,
                hasPrevious = false,
                upNextCount = 2u,
                isEmpty = false,
            ),
        )

        assertEquals(listOf(entry("a"), entry("b")), player.queue.value.manual)
        assertNull(player.queue.value.context)
    }

    @Test
    fun contextLaneIsSplitFromTheManualLane() {
        val feed = UpcomingFeed()
        val player = player(feed)

        player.onQueueValue(
            queueSnapshot(
                manual = listOf(entry("m")),
                context =
                    BridgePlaybackContext(
                        kind = BridgePlaybackSourceKind.RELEASE,
                        sourceTitle = null,
                    ),
                shuffled = false,
                hasNext = true,
                hasPrevious = false,
                upNextCount = 1u,
                isEmpty = false,
            ),
        )

        feed.show(listOf(entry("c1"), entry("c2")))
        // The player reads the context lane's tracks only while the queue screen shows them.
        player.showUpcoming().use {
            shadowOf(Looper.getMainLooper()).idle()

            val projection = player.queue.value
            assertEquals(listOf(entry("m")), projection.manual)
            assertEquals(ListViewDelivery(0, listOf(entry("c1"), entry("c2"))), projection.context?.upcoming)
            assertEquals(2, projection.context?.upcomingTotal)
            assertEquals(BridgePlaybackSourceKind.RELEASE, projection.context?.kind)
            assertEquals(false, projection.shuffled)
        }
    }

    @Test
    fun shuffleModePropagatesWithOrWithoutAContext() {
        val player = player()

        player.onQueueValue(
            queueSnapshot(
                manual = emptyList(),
                context = null,
                shuffled = true,
                hasNext = false,
                hasPrevious = false,
                upNextCount = 0u,
                isEmpty = true,
            ),
        )

        assertNull(player.queue.value.context)
        assertEquals(true, player.queue.value.shuffled)
    }

    @Test
    fun contextKindLibraryPropagates() {
        val player = player()

        player.onQueueValue(
            queueSnapshot(
                manual = emptyList(),
                context =
                    BridgePlaybackContext(
                        kind = BridgePlaybackSourceKind.LIBRARY,
                        sourceTitle = null,
                    ),
                shuffled = false,
                hasNext = true,
                hasPrevious = false,
                upNextCount = 0u,
                isEmpty = false,
            ),
        )

        val context = player.queue.value.context
        assertEquals(BridgePlaybackSourceKind.LIBRARY, context?.kind)
    }

    @Test
    fun emptyUpdateClearsBothLanes() {
        val player = player()
        player.onQueueValue(
            queueSnapshot(
                manual = listOf(entry("a")),
                context =
                    BridgePlaybackContext(
                        kind = BridgePlaybackSourceKind.RELEASE,
                        sourceTitle = null,
                    ),
                shuffled = false,
                hasNext = true,
                hasPrevious = false,
                upNextCount = 1u,
                isEmpty = false,
            ),
        )

        player.onQueueValue(
            queueSnapshot(
                manual = emptyList(),
                context = null,
                shuffled = false,
                hasNext = false,
                hasPrevious = false,
                upNextCount = 0u,
                isEmpty = true,
            ),
        )

        assertEquals(emptyList<BridgeQueueEntry>(), player.queue.value.manual)
        assertNull(player.queue.value.context)
    }

    private fun player(feed: UpcomingFeed = UpcomingFeed()): BaeCorePlayer {
        val context = RuntimeEnvironment.getApplication()
        return BaeCorePlayer(
            applicationLooper = Looper.getMainLooper(),
            appHandle = FakeAppHandle(),
            system = PlaybackSystem(context, AudioFocus(context), PlaybackService::class.java, { false }),
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            queueUpcomingSource = feed.source,
            creditLineText = ::plainCreditText,
        )
    }
}
