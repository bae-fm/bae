package fm.bae.app.playback

import android.os.Looper
import androidx.media3.common.Player
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakePlayback
import fm.bae.app.plainCreditText
import fm.bae.app.session.PlaybackService
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackContext
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/**
 * Skip-to-queue-item ([BaeCorePlayer.handleSeek]'s COMMAND_SEEK_TO_MEDIA_ITEM
 * branch). The Media3 playlist is the now-playing track followed by the up-next
 * entries, so a tapped playlist index resolves to that entry's id and core is
 * told to skip to it. The now-playing slot has no queue-entry id, so seeking to
 * it is a no-op.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class SeekToMediaItemTest {
    private fun entry(id: String) =
        BridgeQueueEntry(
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
                            coverImage = null,
                        ),
                    durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 3u, seconds = 0u),
                    durationMs = 180_000uL,
                    rating = BridgeTrackRating.Hidden,
                ),
        )

    @Test
    fun seekingToAQueueIndexSkipsToThatEntry() {
        val (player, playback) = player()
        playing(player, manual = listOf(entry("a"), entry("b")))

        // Playlist is [cur, track-a, track-b]; index 2 is the second up-next entry.
        (player as Player).seekTo(2, 0L)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals("entry-b", playback.skippedEntryIds.single())
    }

    @Test
    fun seekingPastUpNextSkipsToTheContextEntry() {
        val (player, playback) = player()
        playing(
            player,
            manual = listOf(entry("m")),
            context =
                BridgePlaybackContext(
                    kind = BridgePlaybackSourceKind.RELEASE,
                    sourceTitle = null,
                ),
        )
        // The session's list holds the Up Next entries, then the context's tracks, and one onSessionUpNext call
        // delivers them all.
        player.onSessionUpNext(listOf(entry("m"), entry("c")))
        shadowOf(Looper.getMainLooper()).idle()

        // Playlist is [cur, track-m, track-c]; index 2 is the context entry.
        (player as Player).seekTo(2, 0L)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals("entry-c", playback.skippedEntryIds.single())
    }

    @Test
    fun seekingToTheNowPlayingSlotSkipsNothing() {
        val (player, playback) = player()
        playing(player, manual = listOf(entry("a")))

        // Index 0 is the now-playing track, which is not a queue entry.
        (player as Player).seekTo(0, 0L)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(emptyList<String>(), playback.skippedEntryIds)
    }

    private fun playing(
        player: BaeCorePlayer,
        manual: List<BridgeQueueEntry>,
        context: BridgePlaybackContext? = null,
    ) {
        player.applyPlaybackState(
            playingState(
                trackId = "cur",
                title = "Title cur",
                artistNames = "Artist Name",
                albumId = "album-1",
                albumTitle = "Album Title",
                coverImage = null,
                durationMs = 180_000uL,
            ),
        )
        player.onQueueValue(
            queueSnapshot(
                manual = manual,
                context = context,
                shuffled = false,
                hasNext = true,
                hasPrevious = false,
                upNextCount = manual.size.toUInt(),
                isEmpty = false,
            ),
        )
        player.onSessionUpNext(manual)
        shadowOf(Looper.getMainLooper()).idle()
    }

    private fun player(): Pair<BaeCorePlayer, SkipRecordingPlayback> {
        val playback = SkipRecordingPlayback()
        val player =
            BaeCorePlayer(
                applicationLooper = Looper.getMainLooper(),
                appHandle = FakeAppHandle(playback = playback),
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
                creditLineText = ::plainCreditText,
                scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            )
        return player to playback
    }

    private class SkipRecordingPlayback : FakePlayback() {
        val skippedEntryIds = mutableListOf<String>()

        override suspend fun skipToEntry(entryId: String) {
            skippedEntryIds += entryId
        }
    }
}
