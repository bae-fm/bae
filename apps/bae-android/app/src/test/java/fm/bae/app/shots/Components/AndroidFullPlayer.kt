package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.TrackMenuItems
import fm.bae.app.ui.playback.AndroidFullPlayer
import fm.bae.app.ui.playback.AndroidTransport
import fm.bae.app.ui.playback.AndroidVolumeRow
import fm.bae.app.ui.playback.ExpandedSecondaryControls
import fm.bae.app.ui.playback.SeekLineLook
import fm.bae.app.ui.tracks.nowPlayingMenu
import org.junit.Test
import uniffi.bae_bridge_playback.BridgeRepeatMode

/** The component shots of `AndroidFullPlayer`, one for each row of its preview. */
class AndroidFullPlayerShots : BaeBoardShot() {
    @Test
    fun androidComponentFullPlayerPlaying() = component("android.component.full-player.playing") { FullPlayer(playing) }

    @Test
    fun androidComponentFullPlayerPaused() = component("android.component.full-player.paused") { FullPlayer(playing, isPlaying = false) }

    @Test
    fun androidComponentFullPlayerWaiting() = component("android.component.full-player.waiting") { FullPlayer(playingWaitingOnStorage) }

    @Test
    fun androidComponentFullPlayerRepeatOn() =
        component("android.component.full-player.repeat-on") { FullPlayer(playing, repeatMode = BridgeRepeatMode.CONTEXT) }

    @Test
    fun androidComponentFullPlayerNoCover() = component("android.component.full-player.no-cover") { FullPlayer(withoutCover) }

    @Test
    fun androidComponentFullPlayerLowVolume() = component("android.component.full-player.low-volume") { FullPlayer(playing, volume = 0.2f) }

    @Test
    fun androidComponentFullPlayerVolumeOnTheReceiver() =
        component("android.component.full-player.volume-on-the-receiver") { FullPlayer(playing, receiverWithoutVolume = "Living Room") }

    @Test
    fun androidComponentFullPlayerRemovedFromLibrary() =
        component("android.component.full-player.removed-from-library") { FullPlayer(removed) }

    @Test
    fun androidComponentFullPlayerMenu() = component("android.component.full-player.menu") { FullPlayer(playing, menuOpen = true) }
}

/** The full player as the boards draw it: [staging]'s track, playing or not, at [volume], with repeat set to [repeatMode]. */
@Composable
internal fun FullPlayer(
    staging: PlayerStaging,
    isPlaying: Boolean = true,
    repeatMode: BridgeRepeatMode = BridgeRepeatMode.OFF,
    volume: Float = 0.7f,
    receiverWithoutVolume: String? = null,
    menuOpen: Boolean = false,
) = ScreenScene {
    Covers {
        Box {
            Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
                AndroidFullPlayer(
                    track = staging.track,
                    menu = noTrackActions.nowPlayingMenu(staging.track),
                    failure = null,
                    onCollapse = {},
                    seek = { staging.SeekRow(SeekLineLook.LARGE) },
                    transport = {
                        AndroidTransport(isPlaying, staging.waitsOnStorage, onPrevious = {}, onPlayPause = {}, onNext = {}, full = true)
                    },
                    secondaryControls = { ExpandedSecondaryControls(repeatMode, onCycleRepeat = {}) },
                    volumeRow = { AndroidVolumeRow(volume, false, {}, {}, {}, {}, receiverWithoutVolume) },
                )
            }
            if (menuOpen) {
                OpenMenu(top = MENU_TOP, end = MENU_END) {
                    AndroidMenuItemStyle { noTrackActions.nowPlayingMenu(staging.track)?.let { TrackMenuItems(it, close = {}) } }
                }
            }
        }
    }
}

/** Where the board opens the More menu: its top 4 dp above the foot of More, its right edge at More's. */
private val MENU_TOP = 52.dp
private val MENU_END = 12.dp
