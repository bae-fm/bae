package fm.bae.app.fakecore

import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import uniffi.bae_bridge_shared.BridgePlayOutcome

class FakePlayerTest {
    private val first = RunLibrary.trackId(1, 1)
    private val second = RunLibrary.trackId(1, 2)
    private val warnings = mutableListOf<String>()
    private val player = FakePlayer(null, listOf(RunLibrary.track(1, 1), RunLibrary.track(1, 2))) { warnings += it }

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
            assertEquals(BridgePlayOutcome.StartMissing, player.playTracks(listOf("missing", second), 0u))
            assertEquals(BridgePlayOutcome.NothingToPlay, player.playTracks(emptyList(), 0u))

            assertEquals(queued, player.subscribeSessionUpNext(10u).next())
            assertEquals(status, player.subscribeQueueStatus().next())
        }

    @Test
    fun missingTracksAreOmittedWithoutMovingTheStart() =
        runTest {
            assertEquals(
                BridgePlayOutcome.PlayingWithoutTracks(2u),
                player.playTracks(listOf("missing-before", first, "missing-after", second), 1u),
            )
            assertEquals(listOf(second), player.subscribeSessionUpNext(10u).next().map { it.track.trackId })
        }

    @Test
    fun theRunLibraryPlaysItsSecondRelease() =
        runTest {
            val handle = RunLibrary.handle(AnswerLine(), withSecondRelease = true)

            assertEquals(BridgePlayOutcome.Playing, handle.playback().playRelease(RunLibrary.SECOND_RELEASE_ID, null, false))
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
            assertEquals(
                listOf("skipToEntry could not find queue entry $removed", "removeEntry could not find queue entry $removed"),
                warnings,
            )
        }
}
