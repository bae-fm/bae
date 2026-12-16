package fm.bae.app.fakecore

import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class FakePlayerTest {
    private val first = RunLibrary.trackId(1, 1)
    private val second = RunLibrary.trackId(1, 2)
    private val player = FakePlayer()

    @Test
    fun removingARepeatedTrackRemovesTheRequestedOccurrence() =
        runTest {
            player.playTracks(listOf(first, first, second), 0u)
            val queue = player.subscribeSessionUpNext(10u)
            val upcoming = queue.next()
            assertEquals(listOf(first, second), upcoming.map { it.track.trackId })

            player.removeEntry(upcoming.first().entryId)

            assertEquals(listOf(upcoming.last()), queue.next())
        }

    @Test
    fun startingAnotherContextClearsUpNext() =
        runTest {
            player.playTracks(listOf(first), 0u)
            player.addToQueue(listOf(second))
            val queue = player.subscribeUpNext()
            assertEquals(listOf(second), queue.next().map { it.track.trackId })

            player.playTracks(listOf(first, second), 0u)

            assertEquals(emptyList<Any>(), queue.next())
        }

    @Test
    fun upNextAtTheFirstContextTrackDoesNotOfferPrevious() =
        runTest {
            player.playTracks(listOf(first, second), 0u)
            player.addToQueue(listOf(second))
            player.nextTrack()

            assertFalse(player.subscribeQueueStatus().next().hasPrevious)
        }
}
