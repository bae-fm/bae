package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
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
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LibraryWithoutStorage
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidMatchCode
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NARROW_DIALOG_WIDTH
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeDeviceCutOff
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeProviderSignOut
import uniffi.bae_bridge_settings.bridgeProviderSignOutKey

/** A removal waiting on the person's confirmation. */
sealed interface PendingRemoval {
    data class Person(
        val member: BridgeMember,
        val name: String,
    ) : PendingRemoval

    data class Device(
        val device: BridgeActiveDevice,
    ) : PendingRemoval
}

/**
 * The provider step a removed device needs; its own person, who did the step, tells the library it is done when
 * their account holds the library's storage.
 */
data class CutOffStep(
    val device: ULong,
    val instruction: BridgeProviderSignOut,
    val offersCutOff: Boolean,
)

/** A removed device whose cut-off confirmation changed nothing, and why. */
data class CutOffRetry(
    val device: ULong,
    val reason: BridgeDeviceCutOff,
)

/** Which dialog the people screen shows, if any. */
internal class MembersDialogs {
    var inviting by mutableStateOf(false)
    var addingDevice by mutableStateOf(false)
    var pendingRemoval by mutableStateOf<PendingRemoval?>(null)
    var signOut by mutableStateOf<CutOffStep?>(null)

    /** The removed device whose cut-off confirmation changed nothing: confirming again works later. */
    var cutOffRetry by mutableStateOf<CutOffRetry?>(null)

    /** The open invite shown again, by id; it closes when the invite ends. */
    var shownInvite by mutableStateOf<String?>(null)

    /** Invites whose request dialog the person closed; the invite's row opens it again. */
    var closedRequests by mutableStateOf<Set<String>>(emptySet())

    /** Open an invite from its row: its request to decide, or its code. */
    fun open(invite: BridgeInvite) {
        if (invite.requestToDecide != null) {
            closedRequests = closedRequests - invite.id
        } else {
            shownInvite = invite.id
        }
    }
}

/** The dialogs of People and devices. Each reads its own state, so that one opening or closing runs it alone. */
@Composable
internal fun MembersDialogsShown(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    InviteDialogsShown(session, model, dialogs)
    AddDeviceShown(session, dialogs)
    RemovalConfirmShown(session, model, dialogs)
    SignOutShown(session, model, dialogs)
    CutOffRetryShown(session, model, dialogs)
}

@Composable
private fun AddDeviceShown(
    session: OpenLibrary,
    dialogs: MembersDialogs,
) {
    if (dialogs.addingDevice) {
        AddDeviceDialog(settings = session.appHandle.settingsArea, onDismiss = { dialogs.addingDevice = false })
    }
}

@Composable
private fun RemovalConfirmShown(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    dialogs.pendingRemoval?.let { removal ->
        RemovalConfirmDialog(
            removal = removal,
            onConfirm = {
                dialogs.pendingRemoval = null
                remove(model, session, dialogs, removal)
            },
            onDismiss = { dialogs.pendingRemoval = null },
        )
    }
}

@Composable
private fun SignOutShown(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    dialogs.signOut?.let { step ->
        SignOutDialog(
            step = step,
            onConfirm = {
                dialogs.signOut = null
                confirmCutOff(model, session, dialogs, step.device)
            },
            onDismiss = { dialogs.signOut = null },
        )
    }
}

@Composable
private fun CutOffRetryShown(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    dialogs.cutOffRetry?.let { retry ->
        CutOffRetryDialog(
            reason = retry.reason,
            onTryAgain = {
                dialogs.cutOffRetry = null
                confirmCutOff(model, session, dialogs, retry.device)
            },
            onDismiss = { dialogs.cutOffRetry = null },
        )
    }
}

/** The dialogs of inviting: the form, the shown invite, and its person's request. */
@Composable
private fun InviteDialogsShown(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    InviteFormShown(session, dialogs)
    ShownInviteDialog(session, model, dialogs)
    WaitingRequestShown(session, model, dialogs)
}

@Composable
private fun InviteFormShown(
    session: OpenLibrary,
    dialogs: MembersDialogs,
) {
    if (dialogs.inviting) {
        val recorded by session.configStore.recordedStorage.collectAsState()
        InviteDialog(
            session = session,
            storage = recorded.location,
            onCreated = { id ->
                dialogs.inviting = false
                dialogs.shownInvite = id
            },
            onDismiss = { dialogs.inviting = false },
        )
    }
}

/** The open invite shown again, once its read has returned it. */
@Composable
private fun ShownInviteDialog(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    val shownId = dialogs.shownInvite
    DisposableEffect(model, shownId) {
        if (shownId != null) model.invite.show(shownId)
        onDispose { model.invite.hide() }
    }
    model.invite.shown
        ?.takeIf { it.key == shownId }
        ?.let { read ->
            val invite = read.value
            val storage =
                session.configStore.recordedStorage
                    .collectAsState()
                    .value.location
            if (invite == null) {
                // Once the invite ends, its live query returns no invite, so the screen closes the dialog.
                LaunchedEffect(read) { dialogs.shownInvite = null }
            } else if (storage == null) {
                // A library with an invite always has a location: a bug, told to the person by the snackbar, and the
                // dialog doesn't open empty.
                val bugs = LocalBugReports.current
                LaunchedEffect(read) {
                    bugs.report("show an invite", LibraryWithoutStorage())
                    dialogs.shownInvite = null
                }
            } else {
                InviteShownDialog(
                    session = session,
                    invite = invite,
                    storage = storage,
                    onDismiss = { dialogs.shownInvite = null },
                )
            }
        }
}

/** The join request that waits for a decision, until its dialog is closed or decided. */
@Composable
private fun WaitingRequestShown(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    LaunchedEffect(model, dialogs.closedRequests) { model.waitingRequest.show(dialogs.closedRequests) }
    // When the person closes the dialog, the screen passes its invite to the query, and the dialog stays until the
    // query returns without it.
    model.waitingRequest.shown
        ?.value
        ?.let { invite ->
            JoinRequestDialog(
                invite = invite,
                model = model,
                session = session,
                onClose = { dialogs.closedRequests = dialogs.closedRequests + invite.id },
            )
        }
}

private fun remove(
    model: MembersModel,
    session: OpenLibrary,
    dialogs: MembersDialogs,
    removal: PendingRemoval,
) {
    when (removal) {
        is PendingRemoval.Person -> {
            model.perform("remove a person") { session.appHandle.settingsArea.removeMember(removal.member.id) }
        }

        is PendingRemoval.Device -> {
            model.perform("remove a device") {
                val removed = session.appHandle.settingsArea.removeDevice(removal.device.id)
                dialogs.signOut = removed.instruction?.let { CutOffStep(removal.device.id, it, removed.offersCutOff) }
            }
        }
    }
}

/** Tell the library the person cut a removed device off at the provider. */
private fun confirmCutOff(
    model: MembersModel,
    session: OpenLibrary,
    dialogs: MembersDialogs,
    device: ULong,
) {
    model.perform("confirm a device cut off") {
        val outcome = session.appHandle.settingsArea.confirmDeviceCutOff(device)
        when (outcome) {
            BridgeDeviceCutOff.CONFIRMED -> {}

            BridgeDeviceCutOff.PROVIDER_REQUEST_RUNNING,
            BridgeDeviceCutOff.DEVICE_NOT_GONE,
            -> {
                dialogs.cutOffRetry = CutOffRetry(device, outcome)
            }
        }
    }
}

@Composable
private fun RemovalConfirmDialog(
    removal: PendingRemoval,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val (title, body) =
        when (removal) {
            is PendingRemoval.Person -> {
                stringResource(R.string.members_remove_person_confirm_title, removal.name) to
                    stringResource(R.string.members_remove_person_confirm_body)
            }

            is PendingRemoval.Device -> {
                stringResource(R.string.members_remove_confirm_title) to
                    stringResource(R.string.members_remove_confirm_body, removal.device.name)
            }
        }
    // Removing a person ends their S3 key's use; bae keeps no record of it.
    val forgottenKey = ((removal as? PendingRemoval.Person)?.member?.access as? BridgeMemberAccess.S3AccessKey)
    AndroidDialog(
        onDismissRequest = onDismiss,
        title = title,
        message = body,
        content =
            forgottenKey?.let { key ->
                { Text(context.coreString("core.access_key.forget", mapOf("key" to key.accessKeyId))) }
            },
        action = DialogAction(stringResource(R.string.members_remove), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        modifier = Modifier.countsLayout("RemovalConfirmDialog"),
    )
}

/** After a device is removed: what to do at the provider so it can't reach the storage any more. */
@Composable
private fun SignOutDialog(
    step: CutOffStep,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val instruction = step.instruction
    AndroidDialog(
        onDismissRequest = onDismiss,
        title = stringResource(R.string.device_removed_title),
        width = NARROW_DIALOG_WIDTH,
        content = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
                if (instruction is BridgeProviderSignOut.RemoveAppAccess) {
                    AndroidRow(
                        title = stringResource(R.string.settings_provider),
                        value = cloudProviderLabel(instruction.provider),
                    )
                }
                Text(context.coreString(bridgeProviderSignOutKey(instruction)))
            }
        },
        action =
            if (step.offersCutOff) {
                DialogAction(stringResource(R.string.device_cut_off_confirm), onConfirm)
            } else {
                DialogAction(stringResource(R.string.close), onDismiss)
            },
        dismiss =
            if (step.offersCutOff) {
                DialogAction(stringResource(R.string.device_cut_off_not_yet), onDismiss)
            } else {
                null
            },
        modifier = Modifier.countsLayout("SignOutDialog"),
    )
}

/**
 * An invite's request: the person's name and the number their device
 * shows, to compare before approving. Closing it keeps the request; the
 * invite's row opens it again.
 */
@Composable
private fun JoinRequestDialog(
    invite: BridgeInvite,
    model: MembersModel,
    session: OpenLibrary,
    onClose: () -> Unit,
) {
    val request = invite.requestToDecide ?: return
    val info = remember(request) { request.info() }
    JoinRequestDialogContent(
        name = info.name,
        confirmation = info.confirmation,
        onApprove = {
            model.perform("approve a join request") { session.appHandle.settingsArea.approveJoinRequest(request) }
        },
        onDecline = {
            model.perform("decline a join request") { session.appHandle.settingsArea.declineJoinRequest(request) }
        },
        onClose = onClose,
        modifier = Modifier.countsLayout("JoinRequestDialog"),
    )
}

/** The dialog for a request to join: Decline in the text colour, Approve the one coloured button. */
@Composable
internal fun JoinRequestDialogContent(
    name: String,
    confirmation: String,
    onApprove: () -> Unit,
    onDecline: () -> Unit,
    modifier: Modifier = Modifier,
    onClose: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onClose,
        parts =
            joinRequestParts(
                name = name,
                confirmation = confirmation,
                onApprove = onApprove,
                onDecline = onDecline,
            ),
        modifier = modifier.countsLayout("JoinRequestDialogContent"),
    )
}

@Composable
fun joinRequestParts(
    name: String,
    confirmation: String,
    onApprove: () -> Unit,
    onDecline: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.join_request_title, name),
        message = stringResource(R.string.join_request_match),
        content = { AndroidMatchCode(confirmation, dialog = true) },
        action = DialogAction(stringResource(R.string.join_request_approve), onApprove),
        dismiss = DialogAction(stringResource(R.string.join_request_decline), onDecline),
    )
