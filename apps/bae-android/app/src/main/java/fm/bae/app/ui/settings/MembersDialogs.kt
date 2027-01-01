package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.LocalBugReports
import fm.bae.app.data.LibraryWithoutStorage
import fm.bae.app.session.OpenLibrary
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeDeviceCutOff
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeProviderSignOut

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
        val computerAway = session.syncStatusStore.computerAway()
        AndroidSettingsAddDevice(
            settings = session.appHandle.settingsArea,
            computerAway = { computerAway.value },
            onDismiss = { dialogs.addingDevice = false },
        )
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
        AndroidSettingsInvite(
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

/** The open invite shown again, once its read has returned it, or why that read failed. */
@Composable
private fun ShownInviteDialog(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
) {
    val shownId = dialogs.shownInvite
    DisposableEffect(model, shownId) {
        // While the dialog shows, this device syncs every few seconds, so the invite's request arrives soon after it
        // is sent.
        val hold =
            shownId?.let {
                model.invite.show(it)
                session.appHandle.settingsArea.holdInviteScreenSync()
            }
        onDispose {
            hold?.release()
            model.hideInvite()
        }
    }
    if (shownId == null) return
    val read = model.invite.shown?.takeIf { it.key == shownId }
    if (read == null) {
        model.inviteFailure?.let { failure ->
            InviteUnreadDialog(failure = failure, onDismiss = { dialogs.shownInvite = null })
        }
        return
    }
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
        AndroidSettingsInviteCode(
            session = session,
            invite = invite,
            storage = storage,
            readFailure = { model.inviteFailure },
            onDismiss = { dialogs.shownInvite = null },
        )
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
