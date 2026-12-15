package fm.bae.app.ui.settings

import android.content.Context
import android.icu.text.MeasureFormat
import android.icu.util.Measure
import android.icu.util.MeasureUnit
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.RestorePlaybackPref
import fm.bae.app.currentLocale
import fm.bae.app.data.CastStart
import fm.bae.app.data.castingDeviceName
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidNote
import fm.bae.app.ui.components.AndroidRadio
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.RowSwitch
import fm.bae.app.ui.components.joinsTileAbove
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeListedCastReceiver
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown

/** The Playback page over this library's settings, this device's restore-on-launch choice and the receivers. */
@Composable
internal fun SettingsPlaybackSection(
    session: OpenLibrary,
    config: BridgeConfig,
    ioDispatcher: CoroutineDispatcher,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val context = LocalContext.current
    var restoreOnLaunch by remember { mutableStateOf(RestorePlaybackPref.load(context)) }
    val status by session.castStore.status.collectAsState()
    val receivers by session.castStore.receivers.collectAsState()
    val listsNothing by session.castStore.listsNothing.collectAsState()
    val attemptState by session.castStart.attemptState.collectAsState()
    var pendingDisconnect by remember { mutableStateOf<String?>(null) }

    fun setPlayOnOtherDevices(enabled: Boolean) {
        session.messages.perform("update play on other devices setting") {
            withContext(ioDispatcher) { session.cast.setEnabled(enabled) }
        }
    }

    pendingDisconnect?.let { device ->
        PlayOnStopDialog(
            device = device,
            onConfirm = {
                pendingDisconnect = null
                setPlayOnOtherDevices(false)
            },
            onDismiss = { pendingDisconnect = null },
        )
    }

    PlayOnDiscovery(session.cast, enabled = config.castEnabled)

    AndroidSettingsPlayback(
        pauseBetweenSides = config.pauseBetweenSides,
        countdown = config.sidePauseCountdown,
        loudness = config.loudness,
        restoreOnLaunch = restoreOnLaunch,
        playOnEnabled = config.castEnabled,
        receivers = { receivers },
        listsNothing = { listsNothing },
        connecting = { attemptState as? CastStart.Connecting },
        transcodeFormat = config.castTranscodeFormat,
        onBack = onBack,
        onPauseBetweenSides = {
            session.update("pause", it, ioDispatcher, BridgeSettingsInterface::setPauseBetweenSides)
        },
        onCountdown = { session.update("countdown", it, ioDispatcher, BridgeSettingsInterface::setSidePauseCountdown) },
        onLoudness = { session.update("loudness", it, ioDispatcher, BridgeSettingsInterface::setLoudness) },
        onRestoreOnLaunch = { enabled ->
            restoreOnLaunch = enabled
            RestorePlaybackPref.save(context, enabled)
        },
        onPlayOnEnabledChange = {
            when (val action = castToggleAction(it, castingDeviceName(status))) {
                is CastToggleAction.Apply -> setPlayOnOtherDevices(action.enabled)
                is CastToggleAction.ConfirmDisconnect -> pendingDisconnect = action.device
            }
        },
        onPlayOn = { receiver -> session.castStart.cast(receiver) },
        onDisconnect = session.cast::stopCasting,
        onTranscodeFormatChange = { format ->
            session.messages.perform("update cast conversion format") {
                withContext(ioDispatcher) { session.cast.setTranscodeFormat(format) }
            }
        },
        modifier = modifier.countsLayout("SettingsPlaybackSection"),
    )
}

/** Sets one of the library's playback settings through the bridge, off the main thread. */
private fun <T> OpenLibrary.update(
    setting: String,
    value: T,
    ioDispatcher: CoroutineDispatcher,
    change: suspend BridgeSettingsInterface.(T) -> Unit,
) {
    messages.perform("update $setting setting") { withContext(ioDispatcher) { appHandle.settingsArea.change(value) } }
}

/**
 * The Playback page over the values it shows and the changes it asks for. Restoring on launch is this device's
 * choice, not the library's.
 */
@Composable
fun AndroidSettingsPlayback(
    pauseBetweenSides: Boolean,
    countdown: BridgeSidePauseCountdown,
    loudness: BridgeLoudness,
    restoreOnLaunch: Boolean,
    playOnEnabled: Boolean,
    receivers: () -> List<BridgeListedCastReceiver>,
    listsNothing: () -> Boolean,
    connecting: () -> CastStart.Connecting?,
    transcodeFormat: BridgeCastTranscodeFormat,
    onBack: () -> Unit,
    onPauseBetweenSides: (Boolean) -> Unit,
    onCountdown: (BridgeSidePauseCountdown) -> Unit,
    onLoudness: (BridgeLoudness) -> Unit,
    onRestoreOnLaunch: (Boolean) -> Unit,
    onPlayOnEnabledChange: (Boolean) -> Unit,
    onPlayOn: (BridgeCastReceiver) -> Unit,
    onDisconnect: () -> Unit,
    modifier: Modifier = Modifier,
    onTranscodeFormatChange: (BridgeCastTranscodeFormat) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.settings_playback),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsPlayback"),
    ) {
        Column(
            modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(ThemeSpace.edge),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            AndroidCard {
                AndroidRow(
                    title = stringResource(R.string.settings_pause_between_sides),
                    switch = RowSwitch(pauseBetweenSides, onPauseBetweenSides),
                )
                SidePauseCountdownPicker(
                    pauseBetweenSides = pauseBetweenSides,
                    selected = countdown,
                    onSelect = onCountdown,
                )
                AndroidRow(
                    title = stringResource(R.string.settings_restore_on_launch),
                    subtitle = stringResource(R.string.settings_restore_on_launch_help),
                    switch = RowSwitch(restoreOnLaunch, onRestoreOnLaunch),
                )
            }
            LoudnessChoices(selected = loudness, onSelect = onLoudness)
            SettingsPlayOn(
                enabled = playOnEnabled,
                receivers = receivers,
                listsNothing = listsNothing,
                connecting = connecting,
                transcodeFormat = transcodeFormat,
                onEnabledChange = onPlayOnEnabledChange,
                onCast = onPlayOn,
                onDisconnect = onDisconnect,
                onTranscodeFormatChange = onTranscodeFormatChange,
            )
        }
    }
}

/** The Loudness section: Off, Per track and Per album as radios in one card, and a note on what the last two do. */
@Composable
fun LoudnessChoices(
    selected: BridgeLoudness,
    onSelect: (BridgeLoudness) -> Unit,
) {
    AndroidSection(text = stringResource(R.string.settings_loudness))
    AndroidCard {
        BridgeLoudness.entries.forEach { choice ->
            AndroidRadio(
                label = stringResource(choice.label),
                checked = choice == selected,
                onClick = { onSelect(choice) },
            )
        }
    }
    AndroidNote(stringResource(R.string.settings_loudness_help))
}

private val BridgeLoudness.label: Int
    get() =
        when (this) {
            BridgeLoudness.OFF -> R.string.settings_loudness_off
            BridgeLoudness.TRACK -> R.string.settings_loudness_track
            BridgeLoudness.ALBUM -> R.string.settings_loudness_album
        }

/**
 * Whether a side or disc pause ends on its own, and after how long: a row nested under the
 * pause-between-sides switch, its value as supporting text and a tap opening the choices. While
 * pausing is off there is no pause to count down, so the row shows dimmed and does nothing.
 */
@Composable
fun SidePauseCountdownPicker(
    pauseBetweenSides: Boolean,
    selected: BridgeSidePauseCountdown,
    onSelect: (BridgeSidePauseCountdown) -> Unit,
) {
    val context = LocalContext.current
    val expanded = remember { mutableStateOf(false) }
    // The card sees this box, not the row in it, so the box is what joins the switch row's tile.
    Box(modifier = Modifier.joinsTileAbove().countsLayout("SidePauseCountdownPicker")) {
        AndroidRow(
            title = stringResource(R.string.settings_resume_automatically),
            subtitle = context.sidePauseCountdownLabel(selected),
            nested = true,
            enabled = pauseBetweenSides,
            onClick = { expanded.value = true },
        )
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded.value = false }) {
            BridgeSidePauseCountdown.entries.forEach { choice ->
                AndroidMenuEntry(
                    text = { Text(context.sidePauseCountdownLabel(choice)) },
                    onClick = {
                        expanded.value = false
                        onSelect(choice)
                    },
                )
            }
        }
    }
}

/** How long a countdown choice lasts, in seconds, or null for Never. */
val BridgeSidePauseCountdown.seconds: Int?
    get() =
        when (this) {
            BridgeSidePauseCountdown.OFF -> null
            BridgeSidePauseCountdown.SECONDS5 -> 5
            BridgeSidePauseCountdown.SECONDS15 -> 15
            BridgeSidePauseCountdown.SECONDS30 -> 30
            BridgeSidePauseCountdown.SECONDS45 -> 45
            BridgeSidePauseCountdown.SECONDS60 -> 60
        }

/** A countdown choice in words for the current locale, with the platform's plural for the length. */
fun Context.sidePauseCountdownLabel(countdown: BridgeSidePauseCountdown): String {
    val seconds = countdown.seconds ?: return getString(R.string.settings_resume_never)
    val length =
        MeasureFormat
            .getInstance(currentLocale(), MeasureFormat.FormatWidth.WIDE)
            .format(Measure(seconds, MeasureUnit.SECOND))
    return getString(R.string.settings_resume_after, length)
}
