package fm.bae.app.playback

import android.os.Looper
import androidx.media3.common.Player
import fm.bae.app.BaeRobolectricTestRunner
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
import uniffi.bae_bridge_playback.BridgePlaybackPauseReason
import uniffi.bae_bridge_playback.BridgePlaybackValueState

/**
 * The single-tap transport controls and the volume/mute intake. [BaeCorePlayer]
 * forwards play/pause/stop to core (no local transport mutation), and mirrors
 * core's volume/mute events into the flows the expanded now-playing controls
 * read.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PlaybackControlsTest {
    @Test
    fun togglePlayPausePausesWhilePlaying() {
        val (player, playback) = player()
        player.applyPlaybackState(playingEvent())
        shadowOf(Looper.getMainLooper()).idle()

        player.togglePlayPause()
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(1, playback.pauseCount)
        assertEquals(0, playback.resumeCount)
    }

    @Test
    fun togglePlayPauseResumesWhilePaused() {
        val (player, playback) = player()
        player.applyPlaybackState(pausedEvent())
        shadowOf(Looper.getMainLooper()).idle()

        player.togglePlayPause()
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(1, playback.resumeCount)
        assertEquals(0, playback.pauseCount)
    }

    /** A load shows pause, and a press lands it paused rather than asking core to resume. */
    @Test
    fun togglePlayPausePausesALoad() {
        val (player, playback) = player()
        player.applyPlaybackState(loadingState(nowPlayingTrack(trackId = "next")))
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(true, player.isPlayingOrLoading.value)
        player.togglePlayPause()
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(1, playback.pauseCount)
        assertEquals(0, playback.resumeCount)
    }

    /**
     * The player reports that a load waits on storage while core's loading state says it does, whether or not
     * core has prepared the track, and stops once the track plays.
     */
    @Test
    fun aLoadWaitsOnStorageWhileCoresLoadingStateSaysSo() {
        val (player, _) = player()

        player.applyPlaybackState(loadingState("next"))
        assertEquals(false, player.waitsOnStorage.value)
        player.applyPlaybackState(loadingState("next", waitsOnStorage = true))
        assertEquals(true, player.waitsOnStorage.value)
        player.applyPlaybackState(loadingState(nowPlayingTrack(trackId = "next"), waitsOnStorage = true))
        assertEquals(true, player.waitsOnStorage.value)
        player.applyPlaybackState(playingState(trackId = "next"))

        assertEquals(false, player.waitsOnStorage.value)
    }

    @Test
    fun stopForwardsToCore() {
        val (player, playback) = player()
        player.applyPlaybackState(playingEvent())
        shadowOf(Looper.getMainLooper()).idle()

        (player as Player).stop()
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(1, playback.stopCount)
    }

    @Test
    fun volumeEventUpdatesTheVolumeFlow() {
        val (player, _) = player()

        player.applyValues(playbackValues(BridgePlaybackValueState.Stopped, volume = 0.3f))

        assertEquals(0.3f, player.volume.value)
    }

    @Test
    fun muteEventUpdatesTheMuteFlow() {
        val (player, _) = player()

        player.applyValues(playbackValues(BridgePlaybackValueState.Stopped, isMuted = true))

        assertEquals(true, player.isMuted.value)
    }

    private fun playingEvent() =
        playingState(
            trackId = "cur",
            title = "Title cur",
            artistNames = "Artist Name",
            albumId = "album-1",
            albumTitle = "Album Title",
            coverImage = null,
            durationMs = 180_000uL,
        )

    private fun pausedEvent() =
        pausedState(
            trackId = "cur",
            title = "Title cur",
            artistNames = "Artist Name",
            albumId = "album-1",
            albumTitle = "Album Title",
            coverImage = null,
            durationMs = 180_000uL,
            reason = BridgePlaybackPauseReason.Manual,
        )

    private fun player(): Pair<BaeCorePlayer, ControlRecordingPlayback> {
        val playback = ControlRecordingPlayback()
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

    /** The fake player, also counting stops ([FakePlayback] counts pauses and resumes). */
    private class ControlRecordingPlayback : FakePlayback() {
        var stopCount = 0

        override fun stop() {
            stopCount++
        }
    }
}
