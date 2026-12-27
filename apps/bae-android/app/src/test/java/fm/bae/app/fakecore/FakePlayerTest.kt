package fm.bae.app.fakecore

import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge_playlists.BridgeEntryPlace
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

class FakePlayerTest {
    private val first = RunLibrary.trackId(1, 1)
    private val second = RunLibrary.trackId(1, 2)
    private val warnings = mutableListOf<String>()
    private val tracks = listOf(RunLibrary.track(1, 1), RunLibrary.track(1, 2)).associateBy(BridgeListedTrack::trackId)
    private val player = FakePlayer(null, tracks) { warnings += it }
    private val playlist = "test-playlist"

    private fun playlistWith(vararg trackIds: String) =
        FakePlaylistLibrary(
            line = null,
            initial = listOf(PlaylistFixture(playlist, "Test playlist", BridgeSharing.PRIVATE, trackIds.toList())),
            tracksById = tracks,
            player = player,
        )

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
    fun anUpcomingViewPastTheTailsEndStartsAtItsLastRow() =
        runTest {
            player.playTracks(listOf(first, first, second), 0u)

            val view = player.subscribeUpcomingView(false, BridgeRowsOnScreen(10uL, 14uL, false)).next()

            assertEquals(1uL, view.start)
            assertEquals(listOf(second), view.rows.map { it.entry.track.trackId })
        }

    @Test
    fun startingAnotherContextClearsUpNext() =
        runTest {
            player.playTracks(listOf(first), 0u)
            player.addToQueue(listOf(second))
            val queue = player.subscribeUpNext()
            assertEquals(listOf(second), queue.next().entries.map { it.track.trackId })

            player.playTracks(listOf(first, second), 0u)

            assertEquals(emptyList<Any>(), queue.next().entries)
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
            assertEquals(
                listOf("play skipped missing track missing-before", "play skipped missing track missing-after"),
                warnings,
            )
        }

    @Test
    fun queueCommandsAddOnlyTracksTheLibraryHas() =
        runTest {
            assertEquals(1u, player.addToQueue(listOf(first, "missing-last")))
            assertEquals(2u, player.addNext(listOf("missing-first", second, second)))
            assertEquals(0u, player.addNext(listOf("missing-only")))

            assertEquals(
                listOf(second, second, first),
                player
                    .subscribeUpNext()
                    .next()
                    .entries
                    .map { it.track.trackId },
            )
        }

    @Test
    fun theRunLibraryPlaysItsSecondRelease() =
        runTest {
            val handle = RunLibrary.twoTrackHandle(AnswerLine())

            assertEquals(BridgePlayOutcome.Playing, handle.playback().playRelease(RunLibrary.SECOND_RELEASE_ID, null, false))
        }

    @Test
    fun theRunLibraryAddsSecondReleaseTracksToPlaylists() =
        runTest {
            val handle = RunLibrary.twoTrackHandle(AnswerLine())
            val trackId = RunLibrary.secondReleaseTrackId(1)
            val playlists = handle.playlists() as FakePlaylistLibrary
            val existing = RunLibrary.shortPlaylist().id

            val firstPosition = playlists.appendPlaylistEntry(existing, trackId)
            val secondPosition = playlists.appendPlaylistEntry(existing, trackId)
            assertNotEquals(firstPosition, secondPosition)
            assertEquals(
                listOf(firstPosition to trackId, secondPosition to trackId),
                checkNotNull(playlists.entryRows(existing)).drop(1).map { it.positionId to it.trackRow.track.trackId },
            )

            playlists.movePlaylistEntry(existing, secondPosition, BridgeEntryPlace.Up)
            assertEquals(
                listOf(secondPosition, firstPosition),
                checkNotNull(playlists.entryRows(existing)).drop(1).map { it.positionId },
            )
            assertEquals(BridgePlayOutcome.Playing, playlists.playPlaylist(existing, secondPosition, false))

            playlists.removePlaylistEntry(existing, firstPosition)
            val remaining = checkNotNull(playlists.entryRows(existing)).last()
            assertEquals(secondPosition, remaining.positionId)
            assertEquals(trackId, remaining.trackRow.track.trackId)

            val created = playlists.createPlaylist("Second release tracks", BridgeSharing.PRIVATE, listOf(trackId))
            assertEquals(BridgePlayOutcome.Playing, playlists.playPlaylist(created, null, false))
        }

    @Test
    fun playingFromAnEntryRemovedFromThePlaylistReportsTheMissingStart() =
        runTest {
            val playlists = playlistWith(first)
            val position = checkNotNull(playlists.entryRows(playlist)).single().positionId
            playlists.removePlaylistEntry(playlist, position)

            assertEquals(BridgePlayOutcome.StartMissing, playlists.playPlaylist(playlist, position, shuffle = false))
            assertEquals(BridgePlayOutcome.NothingToPlay, playlists.playPlaylist(playlist, null, shuffle = false))
        }

    @Test
    fun removingAnEntryThatAlreadyLeftReportsAndRecordsTheFailure() =
        runTest {
            val playlists = playlistWith(first)
            val position = checkNotNull(playlists.entryRows(playlist)).single().positionId
            playlists.removePlaylistEntry(playlist, position)

            val error = runCatching { playlists.removePlaylistEntry(playlist, position) }.exceptionOrNull()
            assertEquals(BridgeErrorCategory.Config, (error as BridgeException.Diagnostic).category)
            assertEquals(List(2) { PlaylistCall.RemoveEntry(playlist, position) }, playlists.calls)
            assertEquals(0, playlists.entryRows(playlist)?.size)
        }

    @Test
    fun movingAnEntryAtTheEdgeKeepsItThereAndMovingItAfterRemovalFails() =
        runTest {
            val playlists = playlistWith(first, second)
            val rows = checkNotNull(playlists.entryRows(playlist))
            val bottom = rows.last()
            val position = bottom.positionId
            assertTrue(bottom.canMoveUp)

            playlists.movePlaylistEntry(playlist, position, BridgeEntryPlace.Up)
            val movedUp = checkNotNull(playlists.entryRows(playlist))
            assertEquals(listOf(position, rows.first().positionId), movedUp.map { it.positionId })
            playlists.movePlaylistEntry(playlist, position, BridgeEntryPlace.Up)
            assertEquals(movedUp, playlists.entryRows(playlist))

            assertTrue(movedUp.first().canMoveDown)
            playlists.movePlaylistEntry(playlist, position, BridgeEntryPlace.Down)
            assertEquals(rows, playlists.entryRows(playlist))
            playlists.movePlaylistEntry(playlist, position, BridgeEntryPlace.Down)
            assertEquals(rows, playlists.entryRows(playlist))

            playlists.removePlaylistEntry(playlist, position)
            val error = runCatching { playlists.movePlaylistEntry(playlist, position, BridgeEntryPlace.Down) }.exceptionOrNull()
            assertEquals(BridgeErrorCategory.Config, (error as BridgeException.Diagnostic).category)
            assertEquals(PlaylistCall.MoveEntry(playlist, position, BridgeEntryPlace.Down), playlists.calls.last())
            assertEquals(rows.first().positionId, checkNotNull(playlists.entryRows(playlist)).single().positionId)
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
