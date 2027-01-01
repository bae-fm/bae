package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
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
import uniffi.bae_bridge_settings.BridgeFormerDevice
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMemberRoleChange

/**
 * A person's page with its bar, titled with their [name]. The page reads the [member], their [name], whether this
 * device's person is an admin, the [adminChanges] and the [error] where each shows, not here.
 */
@Composable
fun AndroidSettingsPerson(
    member: () -> BridgeMember,
    name: () -> String,
    selfIsAdmin: () -> Boolean,
    adminChanges: () -> BridgeAdminChanges?,
    callbacks: MemberCallbacks,
    error: () -> DisplayError?,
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
            selfIsAdmin = selfIsAdmin,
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
    val title = stringResource(R.string.people_your_devices)
    PeopleFrame(
        title = { title },
        error = { error },
        onBack = onBack,
        modifier = modifier.countsLayout("AndroidSettingsDevices"),
    ) {
        DevicesPage(member = member, callbacks = callbacks)
    }
}

/** What a person's page shows of the devices a person no longer has. */
private data class FormerDevicesShown(
    val devices: List<BridgeFormerDevice>,
    val count: UInt,
)

/**
 * A person's page: the role changes this device asked for, their role, which an admin changes, removing them from the
 * library, or why they can't be removed while their computer keeps it, and their devices, each removable when allowed.
 * Its body reads nothing: the change list and the notes read where the list is built, and each card reads the values it
 * shows.
 */
@Composable
internal fun PersonPage(
    member: () -> BridgeMember,
    name: () -> String,
    selfIsAdmin: () -> Boolean,
    adminChanges: () -> BridgeAdminChanges?,
    callbacks: MemberCallbacks,
) {
    // Derived, so that a change of role or of name runs neither the devices nor the former devices.
    val devices = remember(member) { derivedStateOf { member().activeDevices } }
    val former =
        remember(
            member,
        ) { derivedStateOf { member().let { FormerDevicesShown(it.formerDevices, it.formerDeviceCount) } } }
    // Only whether there is a change runs the page; each change's state runs its row.
    val hasChanges by rememberAnyChange(adminChanges)
    LazyColumn(
        modifier = Modifier.fillMaxSize().countsLayout("PersonPage"),
        contentPadding = PaddingValues(ThemeSpace.edge),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        if (hasChanges) {
            item { AdminChangesList(changes = adminChanges, onDismiss = callbacks.onDismissChange) }
        }
        item { RoleCard(member = member, name = name, callbacks = callbacks) }
        // An admin removes the other people, and has no Remove for the one whose computer keeps the library.
        member().keepingComputer?.takeIf { selfIsAdmin() }?.let { computer ->
            item { AndroidNote(stringResource(R.string.person_keeps_library, computer, name())) }
        }
        (member().access as? BridgeMemberAccess.S3AccessKey)?.let { key ->
            item {
                AndroidNote(LocalContext.current.coreString("core.access_key.id", mapOf("key" to key.accessKeyId)))
            }
        }
        item { AndroidSection(text = stringResource(R.string.people_devices)) }
        item { DevicesCard(devices = { devices.value }, onAddDevice = null, callbacks = callbacks) }
        item { FormerDevicesIfAny(former = { former.value }) }
    }
}

/** The person's role, with the change this device may ask for, and Remove from library when allowed. */
@Composable
private fun RoleCard(
    member: () -> BridgeMember,
    name: () -> String,
    callbacks: MemberCallbacks,
) {
    val shown = member()
    AndroidCard(modifier = Modifier.countsLayout("RoleCard")) {
        val roleChange = shown.roleChange
        AndroidRow(
            title = stringResource(R.string.people_role),
            subtitle = stringResource(shown.role.labelRes()),
            trailing =
                if (roleChange != null) {
                    { RoleToggle(roleChange) { callbacks.onSetRole(shown, roleChange.role) } }
                } else {
                    null
                },
        )
        if (shown.canRemove) {
            AndroidRow(
                title = stringResource(R.string.members_remove_person),
                action = true,
                destructive = true,
                onClick = { callbacks.onRemovePerson(shown, name()) },
            )
        }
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
        item {
            DevicesCard(
                devices = { member.activeDevices },
                onAddDevice = callbacks.onAddDevice.takeIf { member.isSelf },
                callbacks = callbacks,
            )
        }
        item { FormerDevicesIfAny(former = { FormerDevicesShown(member.formerDevices, member.formerDeviceCount) }) }
    }
}

@Composable
private fun FormerDevicesIfAny(former: () -> FormerDevicesShown) {
    val shown = former()
    if (shown.count > 0u) {
        // The design sets the removed devices a gap of their own below the devices card.
        Box(modifier = Modifier.padding(top = ThemeSpace.related).countsLayout("FormerDevicesIfAny")) {
            FormerDevices(devices = shown.devices, count = shown.count)
        }
    }
}

/** What the device is to the library: this one, the one that keeps the library, or nothing to say. */
@Composable
private fun BridgeActiveDevice.note(): String? =
    when {
        keepsLibrary -> stringResource(R.string.device_keeps_library)
        isSelf -> stringResource(R.string.members_this_device)
        else -> null
    }

/** The person's devices, each removable when allowed, and Add device last when [onAddDevice] is given. */
@Composable
private fun DevicesCard(
    devices: () -> List<BridgeActiveDevice>,
    onAddDevice: (() -> Unit)?,
    callbacks: MemberCallbacks,
) {
    AndroidCard(modifier = Modifier.countsLayout("DevicesCard")) {
        devices().forEach { device ->
            AndroidRow(
                title = device.name,
                subtitle = device.note(),
                trailing = if (device.canRemove) ({ RemoveDeviceButton(device, callbacks) }) else null,
            )
        }
        if (onAddDevice != null) {
            AndroidRow(
                title = stringResource(R.string.members_add_device),
                action = true,
                leadingIcon = SymbolIcons.Add,
                onClick = onAddDevice,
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
