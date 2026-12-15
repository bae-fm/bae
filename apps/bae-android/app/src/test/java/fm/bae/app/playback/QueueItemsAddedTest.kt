package fm.bae.app.playback

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.plainCreditText
import fm.bae.app.session.PlaybackService
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

/**
 * The queue-add confirmation flow ([BaeCorePlayer.onTracksAdded] →
 * [BaeCorePlayer.queueItemsAdded]). Each add returns how many tracks it
 * added, and the app's root shows that number in a snackbar.
 * The contract that matters is that the confirmation is shown once, not held:
 * a collector that subscribes after an add must not see it, so a
 * recomposition or screen change never re-shows a stale "+N added".
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class QueueItemsAddedTest {
    @Test
    fun deliversCountToALiveSubscriber() {
        val player = player()
        val received = mutableListOf<Int>()
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val job = scope.launch { player.queueItemsAdded.collect { received.add(it) } }

        player.onTracksAdded(3)

        assertEquals(listOf(3), received)
        job.cancel()
    }

    @Test
    fun doesNotReplayToASubscriberThatArrivesAfterTheAdd() {
        val player = player()

        // Emitted before anyone is listening: with no replay the confirmation is
        // gone, not buffered for the next collector.
        player.onTracksAdded(3)

        val received = mutableListOf<Int>()
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val job = scope.launch { player.queueItemsAdded.collect { received.add(it) } }

        assertEquals(emptyList<Int>(), received)
        job.cancel()
    }

    @Test
    fun anAddThatPutNoTracksInConfirmsNothing() {
        val player = player()
        val received = mutableListOf<Int>()
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val job = scope.launch { player.queueItemsAdded.collect { received.add(it) } }

        player.onTracksAdded(0)

        assertEquals(emptyList<Int>(), received)
        job.cancel()
    }

    private fun player(): BaeCorePlayer {
        val context = RuntimeEnvironment.getApplication()
        return BaeCorePlayer(
            applicationLooper = Looper.getMainLooper(),
            appHandle = FakeAppHandle(),
            system = PlaybackSystem(context, AudioFocus(context), PlaybackService::class.java, { false }),
            creditLineText = ::plainCreditText,
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
        )
    }
}
