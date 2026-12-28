package fm.bae.app.ui.playback

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.CastStart
import fm.bae.app.data.castEndedFailure
import fm.bae.app.data.castingDevice
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.CastReceiverPlace
import fm.bae.app.ui.components.CastReceiverRows
import fm.bae.app.ui.components.ICON_BUTTON_BAR_BOX
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_playback.BridgeBrowsingFor
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeListedCastReceiver

/** The now-playing bar's Play on control, absent when Play on other devices is turned off. */
@Composable
fun CastButton(session: OpenLibrary) {
    val config by session.configStore.config.collectAsState()
    if (!config.castEnabled) {
        return
    }
    val status by session.castStore.status.collectAsState()
    val castingTo = castingDevice(status)
    val endedFailure = LocalContext.current.castEndedFailure(status)
    var pickerOpen by remember { mutableStateOf(false) }

    if (pickerOpen) {
        // The picker asks for discovery while it is open, and a browse clears the list as it starts.
        DisposableEffect(Unit) {
            session.cast.startDiscovery(BridgeBrowsingFor.PICKER)
            onDispose {
                session.cast.stopDiscovery(BridgeBrowsingFor.PICKER)
                session.castStart.clearFailure()
            }
        }
        AndroidPlaybackCastPicker(
            session = session,
            endedFailure = endedFailure,
            onDismiss = { pickerOpen = false },
        )
    }

    CastBarButton(
        casting = castingTo != null,
        onClick = { pickerOpen = true },
        modifier = Modifier.countsLayout("CastButton"),
    )
}

/** The bar's Play on glyph, in the accent while a receiver plays. */
@Composable
fun CastBarButton(
    casting: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    AndroidIconButton(
        icon = SymbolIcons.Cast,
        contentDescription = stringResource(R.string.cast_button),
        onClick = onClick,
        tone = if (casting) IconTone.ACCENT else IconTone.MUTED,
        box = ICON_BUTTON_BAR_BOX,
        modifier = modifier.countsLayout("CastBarButton"),
    )
}

/**
 * The device picker: why the last device stopped when its link was lost, then the receivers as they
 * answer, the one cast to first with Disconnect, or a searching line while none have.
 */
@Composable
private fun AndroidPlaybackCastPicker(
    session: OpenLibrary,
    endedFailure: DisplayError?,
    onDismiss: () -> Unit,
) {
    val receivers by session.castStore.receivers.collectAsState()
    val listsNothing by session.castStore.listsNothing.collectAsState()
    val connecting by session.castStart.connecting.collectAsState()
    val failure by session.castStart.failure.collectAsState()
    val started by session.castStart.started.collectAsState()
    // The start this sheet began: a sheet opened later has none, so it stays open for an earlier one.
    var asked by remember { mutableStateOf<CastStart.Attempt?>(null) }
    LaunchedEffect(started) {
        if (session.castStart.didStart(asked)) onDismiss()
    }

    AndroidSheet(
        heading = castPickerHeading(),
        onDismiss = onDismiss,
        modifier = Modifier.countsLayout("AndroidPlaybackCastPicker"),
    ) {
        CastPickerContent(
            receivers = receivers,
            listsNothing = listsNothing,
            connecting = connecting,
            failure = failure,
            endedFailure = endedFailure,
            onCast = { receiver -> asked = session.castStart.cast(receiver) },
            onDisconnect = {
                session.cast.stopCasting()
                onDismiss()
            },
        )
    }
}

@Composable
fun castPickerHeading(): AndroidSheetHeading = AndroidSheetHeading(stringResource(R.string.cast_picker_title))

/** The Play on picker's notices and receivers, using the current cast state. */
@Composable
fun CastPickerContent(
    receivers: List<BridgeListedCastReceiver>,
    listsNothing: Boolean,
    connecting: CastStart.Connecting?,
    failure: DisplayError?,
    endedFailure: DisplayError?,
    onCast: (BridgeCastReceiver) -> Unit,
    onDisconnect: () -> Unit,
) {
    PickerFailures(endedFailure = endedFailure, castFailure = failure)
    CastReceiverRows(
        place = CastReceiverPlace.PICKER,
        receivers = receivers,
        listsNothing = listsNothing,
        connecting = connecting,
        onCast = onCast,
        onDisconnect = onDisconnect,
        looking = stringResource(R.string.cast_looking_for_devices),
    )
}

/**
 * Why the last device stopped, when its link was lost, and why the last cast this picker started failed: a
 * receiver's refusal is titled with the receiver's name, over core's line.
 */
@Composable
private fun PickerFailures(
    endedFailure: DisplayError?,
    castFailure: DisplayError?,
) {
    endedFailure?.let { failure ->
        AndroidNotice(
            error = failure,
            tone = StatusTone.WARNING,
            modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related),
        )
    }
    castFailure?.let { failure ->
        val receiver = failure.refusingReceiver
        if (receiver != null) {
            AndroidNotice(
                title = stringResource(R.string.cast_refused_title, receiver),
                advice = failure.line,
                // Details only for a fault core names beyond the line, which the notice shows already.
                error = failure.takeIf { it.detail != null },
                modifier =
                    Modifier
                        .padding(horizontal = ThemeSpace.edge)
                        .padding(bottom = ThemeSpace.related),
                look = NoticeLook.QUIET,
            )
        } else {
            AndroidNotice(
                error = failure,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related),
            )
        }
    }
}
