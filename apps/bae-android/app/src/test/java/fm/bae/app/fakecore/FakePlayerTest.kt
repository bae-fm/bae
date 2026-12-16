package fm.bae.app.fakecore

import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import uniffi.bae_bridge_shared.BridgePlayOutcome

class FakePlayerTest {
    private val first = RunLibrary.trackId(1, 1)
    private val second = RunLibrary.trackId(1, 2)
    private val player = FakePlayer(libraryTracks = listOf(RunLibrary.track(1, 1), RunLibrary.track(1, 2)))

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

    @Test
    fun anInvalidStartLeavesTheQueueAsItWas() =
        runTest {
            player.playTracks(listOf(first, second), 0u)
            player.addToQueue(listOf(first))
            val queued = player.subscribeSessionUpNext(10u).next()
            val status = player.subscribeQueueStatus().next()

            assertEquals(BridgePlayOutcome.StartMissing, player.playTracks(listOf(second), 1u))
            assertEquals(BridgePlayOutcome.NothingToPlay, player.playTracks(emptyList(), 0u))

            assertEquals(queued, player.subscribeSessionUpNext(10u).next())
            assertEquals(status, player.subscribeQueueStatus().next())
        }

    @Test
    fun commandsForAnEntryThatAlreadyLeftLeaveTheQueueAsItWas() =
        runTest {
            player.playTracks(listOf(first, second), 0u)
            val removed =
                player
                    .subscribeSessionUpNext(10u)
                    .next()
                    .single()
                    .entryId
            player.removeEntry(removed)
            player.addToQueue(listOf(second))
            val queued = player.subscribeSessionUpNext(10u).next()

            player.skipToEntry(removed)
            player.removeEntry(removed)

            assertEquals(queued, player.subscribeSessionUpNext(10u).next())
            assertEquals(listOf("removeEntry $removed", "skipToEntry $removed", "removeEntry $removed"), player.transportCalls)
        }
}
