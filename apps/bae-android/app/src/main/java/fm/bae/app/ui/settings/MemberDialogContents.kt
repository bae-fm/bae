package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidMatchCode
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NARROW_DIALOG_WIDTH
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeProviderSignOut
import uniffi.bae_bridge_settings.bridgeProviderSignOutKey

@Composable
internal fun RemovalConfirmDialog(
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
internal fun SignOutDialog(
    step: CutOffStep,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = signOutParts(step, onConfirm, onDismiss),
        modifier = Modifier.countsLayout("SignOutDialog"),
    )
}

/** What the sign-out dialog says and offers for [step]: Cut off and Not yet when it offers a cut-off, else Close. */
@Composable
fun signOutParts(
    step: CutOffStep,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val context = LocalContext.current
    val instruction = step.instruction
    return DialogParts(
        title = stringResource(R.string.device_removed_title),
        width = NARROW_DIALOG_WIDTH,
        content = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.edge)) {
                if (instruction is BridgeProviderSignOut.RemoveAppAccess) {
                    // A label and its value in the dialog's own words, not a settings row.
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(bottom = ThemeSpace.related),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(stringResource(R.string.settings_provider))
                        Text(cloudProviderLabel(instruction.provider))
                    }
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
    )
}

/**
 * An invite's request: the person's name and the number their device
 * shows, to compare before approving. Closing it keeps the request; the
 * invite's row opens it again.
 */
@Composable
internal fun JoinRequestDialog(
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
