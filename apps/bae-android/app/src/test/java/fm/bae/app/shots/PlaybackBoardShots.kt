package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.playback.NowPlaying
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.TrackMenuItems
import fm.bae.app.ui.playback.AndroidFullPlayer
import fm.bae.app.ui.playback.AndroidQueueSection
import fm.bae.app.ui.playback.AndroidTransport
import fm.bae.app.ui.playback.AndroidVolumeRow
import fm.bae.app.ui.playback.ExpandedSecondaryControls
import fm.bae.app.ui.playback.SeekLineLook
import fm.bae.app.ui.tracks.nowPlayingMenu
import org.junit.Test
import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeRepeatMode
import uniffi.bae_bridge_playback.BridgeTrackSpan

internal val removed =
    PlayerStaging(
        elapsedSeconds = 102,
        held = listOf(BridgeTrackSpan(0.0, 0.6)),
        track = NowPlaying(playing.track.trackId, BridgeNowPlayingDisplay.Removed, sidePausePrompt = null),
    )

/** The playback boards' shots: the bar and the full player in the states the boards draw. */
class PlaybackBoardShots : BaeBoardShot() {
    /** The bar while the track playing has been deleted from the library: its title says so, with the plain tile. */
    @Test
    fun androidPlaybackBarTrackRemoved() =
        shot("android.playback.bar.track-removed") {
            ScreenScene { PlayingLibraryScreen(nowPlayingBar = { Bar(removed) }) }
        }

    /** The full player while the track playing has been deleted from the library. */
    @Test
    fun androidPlaybackFullPlayerTrackRemoved() =
        shot("android.playback.full-player.track-removed") {
            FullPlayerOverLibrary(removed) { AndroidVolumeRow(0.7f, false, {}, {}, {}, {}) }
        }

    /** The full player of a track the library holds, with the volume row. */
    @Test
    fun androidPlaybackFullPlayer() =
        shot("android.playback.full-player") {
            FullPlayerOverLibrary(playingLowTideHours) { AndroidVolumeRow(0.7f, false, {}, {}, {}, {}) }
        }

    /** The full player with its More menu open. */
    @Test
    fun androidPlaybackFullPlayerMore() =
        shot("android.playback.full-player.more") {
            FullPlayerOverLibrary(playingLowTideHours, menuOpen = true) { AndroidVolumeRow(0.7f, false, {}, {}, {}, {}) }
        }

    @Test
    fun androidPlaybackFullPlayerNoVolume() =
        shot("android.playback.full-player.no-volume") {
            FullPlayerOverLibrary(playing) { AndroidVolumeRow(0.7f, false, {}, {}, {}, {}, receiverWithoutVolume = "Living Room") }
        }
}

/** Where the boards pin the full player's sheet, from the top of the screen. */
private val FULL_PLAYER_TOP = 40.dp

/**
 * Where the board opens the full player's More menu, from the top of the screen and in from its right edge: its top
 * 4 dp above the foot of More, its right edge at More's.
 */
private val MORE_MENU_TOP = 140.dp
private val MORE_MENU_END = 20.dp

/**
 * The full player as the boards draw it: a sheet over the library, which the scrim dims, with [staging]'s track in the
 * bar behind it and the queue's Up next under the player. With [menuOpen], the More menu is drawn open over it.
 */
@Composable
private fun FullPlayerOverLibrary(
    staging: PlayerStaging,
    menuOpen: Boolean = false,
    volumeRow: @Composable () -> Unit,
) = ScreenScene {
    Box(modifier = Modifier.fillMaxSize()) {
        PlayingLibraryScreen(nowPlayingBar = { Bar(staging) })
        SheetOverScrim(top = FULL_PLAYER_TOP) {
            Covers {
                AndroidFullPlayer(
                    track = staging.track,
                    // The library no longer holds a removed track, so its player has no More.
                    menu = noTrackActions.nowPlayingMenu(staging.track),
                    failure = null,
                    onCollapse = {},
                    seek = { staging.SeekRow(SeekLineLook.LARGE) },
                    transport = {
                        AndroidTransport(true, staging.waitsOnStorage, onPrevious = {}, onPlayPause = {}, onNext = {}, full = true)
                    },
                    secondaryControls = { ExpandedSecondaryControls(BridgeRepeatMode.OFF, onCycleRepeat = {}) },
                    volumeRow = volumeRow,
                )
                AndroidQueueSection(
                    title = stringResource(R.string.queue_section_up_next),
                    clearDescription = stringResource(R.string.queue_clear_up_next),
                    onClear = {},
                )
            }
        }
        if (menuOpen) {
            OpenMenu(top = MORE_MENU_TOP, end = MORE_MENU_END) {
                AndroidMenuItemStyle { noTrackActions.nowPlayingMenu(staging.track)?.let { TrackMenuItems(it, close = {}) } }
            }
        }
    }
}
