package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.StatusChip
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeAdminChange
import uniffi.bae_bridge_settings.BridgeAdminChangeKind
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeMemberRole

/**
 * The admin changes this phone asked for that show in one place: renaming the library, changing a role, removing a
 * person or a device. Each shows waiting until sync publishes it, then done, refused with why, or stopped with why
 * this phone stopped syncing for good before it was made, until the person dismisses it. Nothing shows while there is
 * none: the page shows the list only while [rememberAnyChange] says there is one.
 */
@Composable
internal fun AdminChangesList(
    changes: () -> BridgeAdminChanges?,
    onDismiss: (BridgeAdminChange) -> Unit,
) {
    Column(
        modifier = Modifier.fillMaxWidth().countsLayout("AdminChangesList"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        AndroidSection(text = stringResource(R.string.admin_changes_title))
        AndroidCard { AdminChangeRows(changes = changes, onDismiss = onDismiss) }
    }
}

/**
 * Whether core says there is a change to show. A page reads it where it decides to show [AdminChangesList], so the
 * list itself reads no state and runs once.
 */
@Composable
internal fun rememberAnyChange(changes: () -> BridgeAdminChanges?): State<Boolean> =
    remember(changes) { derivedStateOf { changes()?.any == true } }

/** A row for each change as core hands it over, so a change's new state runs its row and not the list. */
@Composable
private fun AdminChangeRows(
    changes: () -> BridgeAdminChanges?,
    onDismiss: (BridgeAdminChange) -> Unit,
) {
    changes()?.changes?.forEach { change ->
        key(change.operation) { AdminChangeRow(change = change, onDismiss = onDismiss) }
    }
}

@Composable
private fun AdminChangeRow(
    change: BridgeAdminChange,
    onDismiss: (BridgeAdminChange) -> Unit,
) {
    AndroidRow(
        title = change.change.description(),
        subtitle = change.state.whyRes()?.let { stringResource(it) },
        trailing = {
            when (change.state) {
                BridgeAdminChangeState.Waiting -> {
                    StatusChip(stringResource(R.string.admin_change_waiting))
                }

                BridgeAdminChangeState.Done -> {
                    StatusChip(stringResource(R.string.done), tone = StatusTone.SUCCESS)
                }

                is BridgeAdminChangeState.Refused -> {
                    StatusChip(stringResource(R.string.admin_change_refused), tone = StatusTone.DANGER)
                }

                is BridgeAdminChangeState.Stopped -> {
                    StatusChip(stringResource(R.string.admin_change_stopped), tone = StatusTone.DANGER)
                }
            }
            if (change.state != BridgeAdminChangeState.Waiting) {
                AndroidButton(
                    kind = ButtonKind.TEXT,
                    onClick = { onDismiss(change) },
                ) { Text(stringResource(R.string.dismiss)) }
            }
        },
        modifier = Modifier.countsLayout("AdminChangeRow"),
    )
}

/** Why a change ended without being made; null while it waits or once done. */
private fun BridgeAdminChangeState.whyRes(): Int? =
    when (this) {
        BridgeAdminChangeState.Waiting, BridgeAdminChangeState.Done -> null
        is BridgeAdminChangeState.Refused -> reason.labelRes()
        is BridgeAdminChangeState.Stopped -> stop.labelRes()
    }

@Composable
private fun BridgeAdminChangeKind.description(): String {
    val unnamed = stringResource(R.string.members_unnamed)
    return when (this) {
        is BridgeAdminChangeKind.RenameLibrary -> {
            stringResource(R.string.admin_change_rename, name)
        }

        is BridgeAdminChangeKind.SetRole -> {
            when (role) {
                BridgeMemberRole.ADMIN -> stringResource(R.string.admin_change_make_admin, memberName ?: unnamed)
                BridgeMemberRole.MEMBER -> stringResource(R.string.admin_change_make_member, memberName ?: unnamed)
            }
        }

        is BridgeAdminChangeKind.RemoveMember -> {
            stringResource(R.string.admin_change_remove, memberName ?: unnamed)
        }

        is BridgeAdminChangeKind.RemoveDevice -> {
            // A device this phone hasn't read yet has no name to show.
            name?.let { stringResource(R.string.admin_change_remove, it) }
                ?: stringResource(R.string.admin_change_remove_unread_device)
        }

        is BridgeAdminChangeKind.Approve -> {
            stringResource(R.string.admin_change_approve, memberName ?: unnamed)
        }
    }
}
