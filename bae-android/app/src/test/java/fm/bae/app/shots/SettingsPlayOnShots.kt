package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.data.CastStart
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.playback.CastReceiverDetailsRows
import fm.bae.app.ui.playback.CastReceiverMenuItems
import fm.bae.app.ui.playback.CastReceiverRole
import fm.bae.app.ui.settings.AndroidSettingsPlayback
import org.junit.Test
import uniffi.bae_bridge.BridgeCastReceiver
import uniffi.bae_bridge.BridgeCastReceiverList
import uniffi.bae_bridge.BridgeCastTranscodeFormat
import uniffi.bae_bridge.BridgeLoudness
import uniffi.bae_bridge.BridgeRendererKind
import uniffi.bae_bridge.BridgeSidePauseCountdown

/** The shots of the android.settings.playback.receiver* boards: the Play on group of the Playback page. */
class SettingsPlayOnShots : BaeBoardShot() {
    /** The receivers found: Living Room playing, two more. */
    @Test
    fun androidSettingsPlaybackReceiversFound() =
        shot("android.settings.playback.receivers-found") { ScreenScene { Playback(receivers()) } }

    /** Kitchen has held bae's request for five seconds while its owner decides. */
    @Test
    fun androidSettingsPlaybackReceiversOwnerDeciding() =
        shot("android.settings.playback.receivers-owner-deciding") {
            val receivers = receivers()
            ScreenScene { Playback(receivers, CastStart.Connecting(receivers.found.first(), ownerDeciding = true)) }
        }

    /** The search before the first receiver answers. */
    @Test
    fun androidSettingsPlaybackReceiversLooking() =
        shot("android.settings.playback.receivers-looking") {
            ScreenScene { Playback(BridgeCastReceiverList(casting = null, found = emptyList(), isEmpty = true)) }
        }

    /** The ⋮ menu of the receiver playing, open over the Playback page: Details and Disconnect. */
    @Test
    fun androidSettingsPlaybackReceiverMenu() =
        shot("android.settings.playback.receiver-menu") {
            ScreenScene {
                Box(modifier = Modifier.fillMaxSize()) {
                    Playback(receivers())
                    OpenMenu(top = RECEIVER_MENU_TOP, end = RECEIVER_MENU_END) {
                        CastReceiverMenuItems(role = CastReceiverRole.Casting(onDisconnect = {}), onDetails = {}, close = {})
                    }
                }
            }
        }

    /** The Details sheet of the receiver playing, over the Playback page. */
    @Test
    fun androidSettingsPlaybackReceiverDetails() =
        shot("android.settings.playback.receiver-details") {
            val playing = checkNotNull(receivers().casting)
            SheetScene(AndroidSheetHeading(playing.name), behind = { Playback(receivers()) }) {
                CastReceiverDetailsRows(playing)
            }
        }
}

/**
 * The Playback page with Play on other devices on and [receivers] listed, as the boards draw it, bae connecting to
 * the receiver of [connecting] when there is one.
 */
@Composable
private fun Playback(
    receivers: BridgeCastReceiverList,
    connecting: CastStart.Connecting? = null,
) = AndroidSettingsPlayback(
    pauseBetweenSides = true,
    countdown = BridgeSidePauseCountdown.OFF,
    loudness = BridgeLoudness.ALBUM,
    restoreOnLaunch = true,
    playOnEnabled = true,
    receivers = { receivers },
    connecting = { connecting },
    transcodeFormat = BridgeCastTranscodeFormat.MP3,
    onBack = {},
    onPauseBetweenSides = {},
    onCountdown = {},
    onLoudness = {},
    onRestoreOnLaunch = {},
    onPlayOnEnabledChange = {},
    onPlayOn = {},
    onDisconnect = {},
    onTranscodeFormatChange = {},
)

/** Living Room playing, then the rest as core lists them. */
private fun receivers() =
    BridgeCastReceiverList(
        casting = BridgeCastReceiver("cast-living-room", "Living Room", BridgeRendererKind.CAST, "Google Nest Audio", "192.168.1.42", true),
        found =
            listOf(
                BridgeCastReceiver("cast-kitchen", "Kitchen", BridgeRendererKind.AIR_PLAY, "HomePod mini", "192.168.1.63", true),
                BridgeCastReceiver("cast-den", "Den receiver", BridgeRendererKind.DLNA, null, "192.168.1.57", true),
            ),
        isEmpty = false,
    )

/** Where the board opens the menu: under the ⋮ of the receiver playing. */
private val RECEIVER_MENU_TOP = 478.dp
private val RECEIVER_MENU_END = 32.dp
