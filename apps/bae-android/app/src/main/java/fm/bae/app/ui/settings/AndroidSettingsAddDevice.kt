package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidMatchCode
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScanCode
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.bae_bridge_settings.BridgeAddDevice
import uniffi.bae_bridge_settings.BridgeAddDeviceEnd
import uniffi.bae_bridge_settings.BridgeAddDeviceStatus
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_shared.BridgeException

private val logger = BaeLogger("bae.AndroidSettingsAddDevice")

/** What Add device shows of a pairing, as plain values. */
sealed interface AddDeviceFace {
    /** The code to scan or type: no request has come. */
    data object Code : AddDeviceFace

    /** A new device asks to be added, showing [confirmation]. */
    data class Request(
        val deviceName: String,
        val confirmation: String,
    ) : AddDeviceFace

    /** The approved device is on its way in. */
    data class Adding(
        val name: String,
    ) : AddDeviceFace

    /** The device is in. */
    data class Added(
        val name: String,
    ) : AddDeviceFace

    /** The person declined the request: the dialog closes. */
    data object Declined : AddDeviceFace

    /** The code's time passed with no device added: the dialog says so. */
    data object Expired : AddDeviceFace

    /** coven refused the request, so no device was added: the dialog says so. */
    data object Refused : AddDeviceFace

    /** coven no longer holds the pairing: the dialog says its code has ended, as for an expired one. */
    data object Forgotten : AddDeviceFace

    /** The pairing's status can't be read: the dialog says why, until a read of the status answers. */
    data class Unreadable(
        val error: DisplayError,
    ) : AddDeviceFace
}

/**
 * What Add device shows for the last [status] a read gave, null before the first, and for [readFailure], why the
 * read since then failed. The failure takes the place of each step a later status can move on from.
 */
private fun addDeviceFace(
    status: BridgeAddDeviceStatus?,
    readFailure: DisplayError?,
): AddDeviceFace {
    val face = status?.face() ?: AddDeviceFace.Code
    if (readFailure == null) return face
    return when (face) {
        AddDeviceFace.Code,
        is AddDeviceFace.Request,
        is AddDeviceFace.Adding,
        is AddDeviceFace.Unreadable,
        -> AddDeviceFace.Unreadable(readFailure)

        is AddDeviceFace.Added,
        AddDeviceFace.Declined,
        AddDeviceFace.Expired,
        AddDeviceFace.Refused,
        AddDeviceFace.Forgotten,
        -> face
    }
}

private fun BridgeAddDeviceStatus.face(): AddDeviceFace =
    when (this) {
        is BridgeAddDeviceStatus.Waiting -> {
            request?.info()?.let { AddDeviceFace.Request(it.deviceName, it.confirmation) } ?: AddDeviceFace.Code
        }

        is BridgeAddDeviceStatus.Approved -> {
            AddDeviceFace.Adding(deviceName)
        }

        is BridgeAddDeviceStatus.Ended -> {
            when (val end = this.end) {
                is BridgeAddDeviceEnd.Added -> AddDeviceFace.Added(end.name)
                BridgeAddDeviceEnd.Declined -> AddDeviceFace.Declined
                BridgeAddDeviceEnd.Expired -> AddDeviceFace.Expired
                BridgeAddDeviceEnd.Refused -> AddDeviceFace.Refused
            }
        }

        BridgeAddDeviceStatus.Forgotten -> {
            AddDeviceFace.Forgotten
        }
    }

/** What [runPairing] reports of the pairing it runs. */
private sealed interface PairingReport {
    /** The pairing started, with the code a new device takes. */
    data class Started(
        val pairing: BridgeAddDevice,
    ) : PairingReport

    /** The pairing didn't start. */
    data class NotStarted(
        val failure: BridgeException,
    ) : PairingReport

    /** A read of the pairing's status answered. */
    data class Read(
        val status: BridgeAddDeviceStatus,
    ) : PairingReport

    /** Following the pairing, or a read of its status, failed. */
    data class ReadFailed(
        val failure: BridgeException,
    ) : PairingReport
}

/**
 * Runs one pairing until the caller is cancelled: starts it, follows its status in [scope], passes each
 * [PairingReport] to [report], and on cancellation ends it, whatever its status.
 */
private suspend fun runPairing(
    settings: BridgeSettingsInterface,
    scope: CoroutineScope,
    report: (PairingReport) -> Unit,
) {
    val started =
        try {
            settings.addDevice()
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("Failed to start the pairing", e)
            report(PairingReport.NotStarted(e))
            return
        }
    report(PairingReport.Started(started))
    var following: ScreenSubscription<BridgeAddDeviceStatus>? = null
    try {
        following =
            ScreenSubscription(
                settings.followAddDevice(started.id).let { pulled(it::next, it::cancel) },
                scope,
                onValue = { report(PairingReport.Read(it)) },
                onError = { failure ->
                    logger.error("Reading the pairing's status failed", failure)
                    report(PairingReport.ReadFailed(failure))
                },
            )
        awaitCancellation()
    } catch (e: BridgeException) {
        logger.error("Following the pairing failed", e)
        report(PairingReport.ReadFailed(e))
        awaitCancellation()
    } finally {
        following?.stop()
        withContext(NonCancellable) {
            try {
                settings.endAddDevice(started.id)
            } catch (e: BridgeException) {
                logger.error("Ending the pairing failed", e)
            }
        }
    }
}

/**
 * Adds another of this person's devices: a pairing, started on demand, whose
 * code shows as a QR the new device scans and as text to type there instead.
 * While it shows the code, it follows the pairing's status: a new device's
 * request replaces the code with the number to compare, and once the device
 * is in the dialog says so. While the status can't be read, the dialog says why
 * until it reads again. [computerAway] names the computer that keeps the library
 * while it does not answer, which the new device waits for. Closing the dialog
 * ends the pairing.
 */
@Composable
fun AndroidSettingsAddDevice(
    settings: BridgeSettingsInterface,
    computerAway: () -> String?,
    onDismiss: () -> Unit,
) {
    val errors = LocalErrorDisplays.current
    val scope = rememberScreenScope()
    var adding by remember { mutableStateOf<BridgeAddDevice?>(null) }
    var status by remember { mutableStateOf<BridgeAddDeviceStatus?>(null) }
    var readFailure by remember { mutableStateOf<DisplayError?>(null) }
    // Why the pairing didn't start, or why adding or declining a request failed.
    var error by remember { mutableStateOf<DisplayError?>(null) }

    // A cancellation shows nothing: the dialog stays as it is.
    fun show(
        failure: BridgeException,
        keep: (DisplayError) -> Unit,
    ) {
        val shown = errors.display(failure)
        if (shown == null) {
            logger.debug("adding a device was cancelled; nothing shows")
        } else {
            keep(shown)
        }
    }

    LaunchedEffect(Unit) {
        runPairing(settings, scope) { report ->
            when (report) {
                is PairingReport.Started -> {
                    adding = report.pairing
                }

                is PairingReport.NotStarted -> {
                    show(report.failure) { error = it }
                }

                is PairingReport.Read -> {
                    status = report.status
                    readFailure = null
                }

                is PairingReport.ReadFailed -> {
                    show(report.failure) { readFailure = it }
                }
            }
        }
    }

    // Derived, so that the dialog runs again only when what it shows changes: a status that asks nothing shows the
    // code.
    val face = remember { derivedStateOf { addDeviceFace(status, readFailure) } }

    fun request() = (status as? BridgeAddDeviceStatus.Waiting)?.request

    fun decide(decision: suspend () -> Unit) {
        error = null
        scope.launch {
            try {
                decision()
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                logger.error("Deciding on the request failed", e)
                show(e) { error = it }
            }
        }
    }
    val dismiss by rememberUpdatedState(onDismiss)
    LaunchedEffect(face) { snapshotFlow { face.value }.collect { if (it == AddDeviceFace.Declined) dismiss() } }

    // The dialog reads none of its states: the body reads the code and the failure, the parts the face.
    AddDeviceDialogContent(
        adding = { adding },
        computerAway = computerAway,
        face = { face.value },
        error = { error },
        onApprove = { request()?.let { decide { settings.approveAddDevice(it) } } },
        onDecline = { request()?.let { decide { settings.declineAddDevice(it) } } },
        onDismiss = onDismiss,
        modifier = Modifier.countsLayout("AndroidSettingsAddDevice"),
    )
}

/**
 * The dialog body, by where the pairing is: a new device's request, to add
 * when its screen shows the number, with any [error] from answering it; the
 * name of the device that was added; why its status can't be read; or until
 * then the code in [adding] to scan or type, a spinner while it starts, and
 * [error] in the spinner's place when it can't start.
 */
@Composable
fun AddDeviceDialogContent(
    adding: () -> BridgeAddDevice?,
    computerAway: () -> String?,
    face: () -> AddDeviceFace,
    error: () -> DisplayError?,
    onApprove: () -> Unit,
    onDecline: () -> Unit,
    modifier: Modifier = Modifier,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            addDeviceParts(
                adding = adding,
                computerAway = computerAway,
                face = face,
                error = error,
                onApprove = onApprove,
                onDecline = onDecline,
                onDismiss = onDismiss,
            ),
        modifier = modifier.countsLayout("AddDeviceDialogContent"),
    )
}

@Composable
fun addDeviceParts(
    adding: () -> BridgeAddDevice?,
    computerAway: () -> String?,
    face: () -> AddDeviceFace,
    error: () -> DisplayError?,
    onApprove: () -> Unit,
    onDecline: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val request = face() as? AddDeviceFace.Request
    return if (request != null) {
        addDeviceRequestParts(request, error, onApprove, onDecline)
    } else {
        DialogParts(
            width = WIDE_DIALOG_WIDTH,
            title = stringResource(R.string.add_device_title),
            content = { AddDeviceBody(adding = adding, computerAway = computerAway, face = face, error = error) },
            action = DialogAction(stringResource(R.string.done), onDismiss),
        )
    }
}

/** A new device's request: Decline in the text colour, Add the one coloured button. */
@Composable
private fun addDeviceRequestParts(
    request: AddDeviceFace.Request,
    error: () -> DisplayError?,
    onApprove: () -> Unit,
    onDecline: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.join_request_title, request.deviceName),
        message = stringResource(R.string.add_device_request_match),
        content = {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                AndroidMatchCode(request.confirmation, dialog = true)
                error()?.let {
                    Spacer(modifier = Modifier.height(ThemeSpace.related))
                    AndroidNotice(it, look = NoticeLook.QUIET)
                }
            }
        },
        action = DialogAction(stringResource(R.string.onboarding_add_action), onApprove),
        dismiss = DialogAction(stringResource(R.string.join_request_decline), onDecline),
    )

/** The sheet's body when no request is showing: the code, a line saying where the pairing ended, or a spinner. */
@Composable
private fun AddDeviceBody(
    adding: () -> BridgeAddDevice?,
    computerAway: () -> String?,
    face: () -> AddDeviceFace,
    error: () -> DisplayError?,
) {
    val shownFace = face()
    val code = adding()
    val failure = error()
    Column(
        modifier = Modifier.verticalScroll(rememberScrollState()).countsLayout("AddDeviceBody"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.edge),
    ) {
        when {
            shownFace is AddDeviceFace.Added -> {
                AddDeviceOutcome(stringResource(R.string.add_device_added, shownFace.name))
            }

            shownFace is AddDeviceFace.Expired || shownFace is AddDeviceFace.Forgotten -> {
                AddDeviceOutcome(stringResource(R.string.pair_ended_title))
                Text(
                    text = stringResource(R.string.add_device_ended_text),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }

            shownFace is AddDeviceFace.Refused -> {
                Text(
                    text = stringResource(R.string.add_device_refused),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.onSurface,
                )
            }

            shownFace is AddDeviceFace.Adding -> {
                AndroidSpinner(text = stringResource(R.string.add_device_adding, shownFace.name))
            }

            shownFace is AddDeviceFace.Unreadable -> {
                AndroidNotice(shownFace.error, look = NoticeLook.QUIET)
            }

            code != null -> {
                // Copy and Share hand out the code to type; the QR code holds the key
                // on S3, so a device that scans it asks for none.
                AndroidScanCode(
                    instruction = stringResource(R.string.add_device_instructions),
                    qr = code.qrText,
                    code = code.code,
                )
                ComputerAwayNotice(computerAway)
            }

            failure != null -> {
                AndroidNotice(failure, look = NoticeLook.QUIET)
            }

            else -> {
                AndroidSpinner(text = stringResource(R.string.add_device_making_code))
            }
        }
    }
}

@Composable
private fun AddDeviceOutcome(text: String) {
    Text(
        text = text,
        style = ThemeText.androidBodyLarge.style.copy(lineHeight = ThemeText.body.style.lineHeight),
        color = MaterialTheme.colorScheme.onSurface,
        modifier = Modifier.countsLayout("AddDeviceOutcome"),
    )
}
