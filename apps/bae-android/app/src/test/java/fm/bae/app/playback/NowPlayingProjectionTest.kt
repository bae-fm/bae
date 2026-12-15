package fm.bae.app.playback

import androidx.media3.common.MediaMetadata
import androidx.media3.common.Timeline
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.plainCreditText
import fm.bae.app.session.PlaybackService
import fm.bae.app.testCoverRef
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeTimelinePoint
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/**
 * The MediaSession playlist projection (BaeCorePlayer.orderedMetas). The
 * current track is held separately from core's up-next queue, so the projection
 * must reinsert it at the front — otherwise the lock screen / notification show
 * the wrong (first up-next) track.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class NowPlayingProjectionTest {
    private fun meta(id: String) =
        BaeCorePlayer.Meta(
            entryId = "entry-$id",
            trackId = id,
            display = libraryDisplay(trackId = id, title = "Title $id"),
        )

    @Test
    fun prependsCurrentWhenQueueHasUpNextTracks() {
        val result =
            BaeCorePlayer.orderedMetas(
                entries = listOf(meta("up1"), meta("up2")),
                current = meta("cur"),
            )
        assertEquals(listOf("cur", "up1", "up2"), result.map { it.trackId })
    }

    @Test
    fun currentOnlyWhenQueueEmpty() {
        val result = BaeCorePlayer.orderedMetas(entries = emptyList(), current = meta("cur"))
        assertEquals(listOf("cur"), result.map { it.trackId })
    }

    /** The current track queued again is an entry of its own, which plays it
     *  again where it is queued. */
    @Test
    fun aQueuedEntryOfTheCurrentTrackStaysWhereItIsQueued() {
        val current = meta("cur").copy(entryId = null)
        val result =
            BaeCorePlayer.orderedMetas(
                entries = listOf(meta("up1"), meta("cur"), meta("up2")),
                current = current,
            )
        assertEquals(listOf("cur", "up1", "cur", "up2"), result.map { it.trackId })
        assertEquals(listOf(null, "entry-up1", "entry-cur", "entry-up2"), result.map { it.entryId })
    }

    @Test
    fun emptyWhenNothingPlaying() {
        val result = BaeCorePlayer.orderedMetas(entries = emptyList(), current = null)
        assertEquals(emptyList<String>(), result.map { it.trackId })
    }

    @Test
    fun currentMediaItemCarriesLockScreenMetadata() {
        val player = player()
        player.applyPlaybackState(
            playingState(
                trackId = "cur",
                title = "Title cur",
                artistNames = "Artist Name",
                albumId = "album-1",
                albumTitle = "Album Title",
                coverImage = testCoverRef("cover-1"),
                durationMs = 185_000uL,
            ),
        )

        val window = player.currentTimeline.getWindow(0, Timeline.Window())
        val mediaItem = window.mediaItem
        val metadata = mediaItem.mediaMetadata
        val sessionMetadata = player.mediaMetadata

        assertEquals("cur", mediaItem.mediaId)
        assertEquals(185_000_000L, window.durationUs)
        assertEquals(coverUri(RuntimeEnvironment.getApplication(), testCoverRef("cover-1")), metadata.artworkUri)
        assertNull(metadata.artworkData)
        assertEquals("Title cur", sessionMetadata.title)
        assertEquals("Title cur", metadata.title)
        assertEquals("Artist Name", metadata.artist)
        assertEquals("Album Title", metadata.albumTitle)
        assertEquals(185_000L, metadata.durationMs)
        assertEquals(MediaMetadata.MEDIA_TYPE_MUSIC, metadata.mediaType)
        assertEquals(true, metadata.isPlayable)
        assertEquals(false, metadata.isBrowsable)
    }

    @Test
    fun positionKeepsThePlaylistAndAnUpNextChangeReplacesIt() {
        val player = player()
        player.onSessionUpNext(listOf(entry("up1")))
        player.applyPlaybackState(playingState(trackId = "cur", durationMs = 185_000uL))
        val playing = player.currentTimeline

        player.applyTimeline(timeline(line(trackId = "cur", positionMs = 1_000)))
        assertSame(playing, player.currentTimeline)

        player.onSessionUpNext(listOf(entry("up2")))
        assertNotSame(playing, player.currentTimeline)
        assertEquals(
            "up2",
            player.currentTimeline
                .getWindow(1, Timeline.Window())
                .mediaItem.mediaId,
        )
    }

    @Test
    fun replacedCoverChangesTheArtworkUri() {
        val player = player()
        val first = testCoverRef("cover-1")
        val replaced = first.copy(version = "2")
        player.applyPlaybackState(playingState(trackId = "cur", coverImage = first))
        player.applyPlaybackState(pausedState(trackId = "cur", coverImage = replaced))

        assertEquals(
            coverUri(RuntimeEnvironment.getApplication(), replaced),
            player.currentMediaItem?.mediaMetadata?.artworkUri,
        )
    }

    private fun entry(trackId: String) =
        BridgeQueueEntry(
            entryId = "entry-$trackId",
            track =
                BridgeListedTrack(
                    trackId = trackId,
                    display =
                        BridgeTrackDisplay(
                            title = "Title $trackId",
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

    private fun line(
        trackId: String,
        positionMs: Long,
    ) = BridgeTimelinePoint(
        trackId = trackId,
        positionMs = positionMs,
        durationMs = 185_000uL,
        moving = true,
        atMs = 0,
        seeks = 0uL,
    )

    private fun player(): BaeCorePlayer {
        val context = RuntimeEnvironment.getApplication()
        val looper = android.os.Looper.getMainLooper()
        val handle = FakeAppHandle()
        return BaeCorePlayer(
            applicationLooper = looper,
            appHandle = handle,
            system = PlaybackSystem(context, AudioFocus(context), PlaybackService::class.java, { false }),
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            creditLineText = ::plainCreditText,
        )
    }
}
