package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.data.CastStart
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.CastReceiverDetailsRows
import fm.bae.app.ui.components.CastReceiverMenuItems
import fm.bae.app.ui.components.CastReceiverRole
import fm.bae.app.ui.settings.AndroidSettingsPlayback
import org.junit.Test
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeListedCastReceiver
import uniffi.bae_bridge_playback.BridgeRendererKind
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown

/** The shots of the android.settings.playback.receiver* boards: the Play on group of the Playback page. */
class SettingsPlayOnShots : BaeBoardShot() {
    /** The receivers found: Living Room playing, two more. */
    @Test
    fun androidSettingsPlaybackReceiversFound() =
        shot("android.settings.playback.receivers-found") { ScreenScene { Playback(receivers()) } }

    /** Kitchen has held bae's request for five seconds while its owner decides. */
    @Test
    fun androidSettingsPlaybackReceiversOwnerDeciding() =
        shot("android.settings.playback.receivers-owner-deciding", enterMillis = SPINNER_ARC_MILLIS) {
            val receivers = receivers()
            ScreenScene { Playback(receivers, CastStart.Connecting(receivers[1].receiver, ownerDeciding = true)) }
        }

    /** The search before the first receiver answers. */
    @Test
    fun androidSettingsPlaybackReceiversLooking() =
        shot("android.settings.playback.receivers-looking", enterMillis = SPINNER_ARC_MILLIS) {
            ScreenScene { Playback(emptyList()) }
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
            val playing = receivers().single { it.isCasting }.receiver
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
    receivers: List<BridgeListedCastReceiver>,
    connecting: CastStart.Connecting? = null,
) = AndroidSettingsPlayback(
    pauseBetweenSides = true,
    countdown = BridgeSidePauseCountdown.OFF,
    loudness = BridgeLoudness.ALBUM,
    restoreOnLaunch = true,
    playOnEnabled = true,
    receivers = { receivers },
    listsNothing = { receivers.isEmpty() },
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
    listOf(
        BridgeListedCastReceiver(
            BridgeCastReceiver("cast-living-room", "Living Room", BridgeRendererKind.CAST, "Google Nest Audio", "192.168.1.42", true),
            isCasting = true,
        ),
        BridgeListedCastReceiver(
            BridgeCastReceiver("cast-kitchen", "Kitchen", BridgeRendererKind.AIR_PLAY, "HomePod mini", "192.168.1.63", true),
            isCasting = false,
        ),
        BridgeListedCastReceiver(
            BridgeCastReceiver("cast-den", "Den receiver", BridgeRendererKind.DLNA, null, "192.168.1.57", true),
            isCasting = false,
        ),
    )

/** Where the board opens the menu: under the ⋮ of the receiver playing. */
private val RECEIVER_MENU_TOP = 734.dp
private val RECEIVER_MENU_END = 32.dp
