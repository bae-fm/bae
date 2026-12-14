package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidMoreMenu
import fm.bae.app.ui.components.AndroidNote
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMemberRoleChange

/** A person's page with its bar, titled with their [name]. */
@Composable
fun AndroidSettingsPerson(
    member: BridgeMember,
    name: String,
    adminChanges: BridgeAdminChanges?,
    callbacks: MemberCallbacks,
    error: DisplayError?,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    PeopleFrame(
        title = name,
        error = error,
        onBack = onBack,
        modifier = modifier.countsLayout("AndroidSettingsPerson"),
    ) {
        PersonPage(
            member = member,
            name = name,
            adminChanges = adminChanges,
            callbacks = callbacks,
        )
    }
}

/** This person's own devices with their bar. */
@Composable
fun AndroidSettingsDevices(
    member: BridgeMember,
    callbacks: MemberCallbacks,
    error: DisplayError?,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    PeopleFrame(
        title = stringResource(R.string.people_your_devices),
        error = error,
        onBack = onBack,
        modifier = modifier.countsLayout("AndroidSettingsDevices"),
    ) {
        DevicesPage(member = member, callbacks = callbacks)
    }
}

/**
 * A person's page: the role changes this device asked for, their role, which an admin changes, removing them from the
 * library, and their devices, each removable when allowed.
 */
@Composable
internal fun PersonPage(
    member: BridgeMember,
    name: String,
    adminChanges: BridgeAdminChanges?,
    callbacks: MemberCallbacks,
) {
    LazyColumn(
        modifier = Modifier.fillMaxSize().countsLayout("PersonPage"),
        contentPadding = PaddingValues(ThemeSpace.edge),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        if (adminChanges?.any == true) {
            item { AdminChangesList(changes = adminChanges, onDismiss = callbacks.onDismissChange) }
        }
        item {
            AndroidCard {
                val roleChange = member.roleChange
                AndroidRow(
                    title = stringResource(R.string.people_role),
                    subtitle = stringResource(member.role.labelRes()),
                    trailing =
                        if (roleChange != null) {
                            { RoleToggle(roleChange) { callbacks.onSetRole(member, roleChange.role) } }
                        } else {
                            null
                        },
                )
                if (member.canRemove) {
                    AndroidRow(
                        title = stringResource(R.string.members_remove_person),
                        action = true,
                        destructive = true,
                        onClick = { callbacks.onRemovePerson(member, name) },
                    )
                }
            }
        }
        (member.access as? BridgeMemberAccess.S3AccessKey)?.let { key ->
            item {
                AndroidNote(LocalContext.current.coreString("core.access_key.id", mapOf("key" to key.accessKeyId)))
            }
        }
        item { AndroidSection(text = stringResource(R.string.people_devices)) }
        item { DevicesCard(member = member, callbacks = callbacks, addLast = false) }
        item { FormerDevicesIfAny(member) }
    }
}

/** Offers the role change the library allows for this person. */
@Composable
private fun RoleToggle(
    change: BridgeMemberRoleChange,
    onClick: () -> Unit,
) {
    val label =
        when (change.role) {
            BridgeMemberRole.ADMIN -> R.string.members_make_admin
            BridgeMemberRole.MEMBER -> R.string.members_make_member
        }
    AndroidButton(
        kind = ButtonKind.TEXT,
        onClick = onClick,
        modifier = Modifier.countsLayout("RoleToggle"),
        enabled = change.enabled,
    ) { Text(stringResource(label)) }
}

/** This person's own devices: this one reads "This device" with no Remove, and Add device is last. */
@Composable
internal fun DevicesPage(
    member: BridgeMember,
    callbacks: MemberCallbacks,
) {
    LazyColumn(
        modifier = Modifier.fillMaxSize().countsLayout("DevicesPage"),
        contentPadding = PaddingValues(ThemeSpace.edge),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        item { DevicesCard(member = member, callbacks = callbacks, addLast = true) }
        item { FormerDevicesIfAny(member) }
    }
}

@Composable
private fun FormerDevicesIfAny(member: BridgeMember) {
    if (member.formerDeviceCount > 0u) {
        // The design sets the removed devices a gap of their own below the devices card.
        Box(modifier = Modifier.padding(top = ThemeSpace.related).countsLayout("FormerDevicesIfAny")) {
            FormerDevices(devices = member.formerDevices, count = member.formerDeviceCount)
        }
    }
}

@Composable
private fun DevicesCard(
    member: BridgeMember,
    callbacks: MemberCallbacks,
    addLast: Boolean,
) {
    AndroidCard(modifier = Modifier.countsLayout("DevicesCard")) {
        member.activeDevices.forEach { device ->
            AndroidRow(
                title = device.name,
                subtitle = if (device.isSelf) stringResource(R.string.members_this_device) else null,
                trailing = if (device.canRemove) ({ RemoveDeviceButton(device, callbacks) }) else null,
            )
        }
        if (addLast && member.isSelf) {
            AndroidRow(
                title = stringResource(R.string.members_add_device),
                action = true,
                leadingIcon = SymbolIcons.Add,
                onClick = callbacks.onAddDevice,
            )
        }
    }
}

@Composable
private fun RemoveDeviceButton(
    device: BridgeActiveDevice,
    callbacks: MemberCallbacks,
) {
    AndroidMoreMenu(modifier = Modifier.countsLayout("RemoveDeviceButton")) { close ->
        AndroidMenuEntry(
            text = { Text(stringResource(R.string.members_remove_menu)) },
            onClick = {
                close()
                callbacks.onRemoveDevice(device)
            },
        )
    }
}
