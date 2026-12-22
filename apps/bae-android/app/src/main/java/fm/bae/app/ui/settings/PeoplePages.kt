package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.RowIcon
import fm.bae.app.ui.components.faceOrTile
import fm.bae.app.ui.navigation.PeoplePage
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeHistorySharing
import uniffi.bae_bridge_settings.BridgeInviteEntry
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMembersView

/**
 * What this person can do to themselves on the first page: rename, set or clear their picture, and choose who sees
 * their plays. [setAvatar] sets the picture to the image in the bytes, or clears it with null; it returns once
 * the write has, and shows its failure. [show] shows a failure of the page itself, such as a picked image that
 * cannot be read.
 */
class YouActions(
    val errors: ErrorDisplays,
    val rename: suspend (String) -> Unit,
    val setAvatar: suspend (ByteArray?) -> Unit,
    val show: (DisplayError) -> Unit,
    val setHistory: (BridgeHistorySharing) -> Unit,
)

/**
 * The first page with its bar: People and devices. It reads none of its values itself: each card reads the ones it
 * shows, by their lambdas.
 */
@Composable
fun AndroidSettingsPeople(
    you: YouActions,
    people: () -> BridgeMembersView,
    selfIsAdmin: () -> Boolean,
    invites: () -> List<BridgeInviteEntry>,
    adminChanges: () -> BridgeAdminChanges?,
    callbacks: MemberCallbacks,
    inviteCallbacks: InviteCallbacks,
    offline: () -> Boolean,
    error: () -> DisplayError?,
    onOpen: (PeoplePage) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val title = stringResource(R.string.members_title)
    PeopleFrame(
        title = { title },
        error = error,
        onBack = onBack,
        modifier = modifier.countsLayout("AndroidSettingsPeople"),
    ) {
        PeopleHome(
            you = you,
            people = people,
            selfIsAdmin = selfIsAdmin,
            invites = invites,
            adminChanges = adminChanges,
            callbacks = callbacks,
            inviteCallbacks = inviteCallbacks,
            offline = offline,
            onOpen = onOpen,
        )
    }
}

/**
 * The first page: You (name, role, listening history, devices) and People, one row for each other person, with the
 * invites this device has open. A person's row opens their page only for an admin: a member has nothing to do there.
 * The page reads nothing in its own body: the change list reads its changes where the list is built, and each card
 * reads its own values.
 */
@Composable
internal fun PeopleHome(
    you: YouActions,
    people: () -> BridgeMembersView,
    selfIsAdmin: () -> Boolean,
    invites: () -> List<BridgeInviteEntry>,
    adminChanges: () -> BridgeAdminChanges?,
    callbacks: MemberCallbacks,
    inviteCallbacks: InviteCallbacks,
    offline: () -> Boolean,
    onOpen: (PeoplePage) -> Unit,
) {
    // Derived, so that an answer that changes only the others runs the You card no more than it runs it.
    val me = remember(people) { derivedStateOf { people().own } }
    val others = remember(people) { derivedStateOf { people().others } }
    // Only whether there is a change runs the page; each change's state runs its row.
    val hasChanges by rememberAnyChange(adminChanges)
    LazyColumn(
        modifier = Modifier.fillMaxSize().countsLayout("PeopleHome"),
        // A section heading first on the page counts on a gap above it, so the page starts 8dp, not 16, from the bar.
        contentPadding =
            PaddingValues(
                start = ThemeSpace.edge,
                top = ThemeSpace.related,
                end = ThemeSpace.edge,
                bottom = ThemeSpace.edge,
            ),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        if (hasChanges) {
            item { AdminChangesList(changes = adminChanges, onDismiss = callbacks.onDismissChange) }
        }
        item { AndroidSection(text = stringResource(R.string.members_you)) }
        item { YouCard(you = you, me = { me.value }, onOpenDevices = { onOpen(PeoplePage.Devices) }) }
        item { AndroidSection(text = stringResource(R.string.people_people)) }
        item {
            PeopleCard(
                others = { others.value },
                selfIsAdmin = selfIsAdmin,
                invites = invites,
                callbacks = callbacks,
                inviteCallbacks = inviteCallbacks,
                offline = offline,
                onOpen = onOpen,
            )
        }
    }
}

/** The other people, one row each, then the invites this device has open and, for an admin, the Invite row. */
@Composable
private fun PeopleCard(
    others: () -> List<BridgeLibraryMember>,
    selfIsAdmin: () -> Boolean,
    invites: () -> List<BridgeInviteEntry>,
    callbacks: MemberCallbacks,
    inviteCallbacks: InviteCallbacks,
    offline: () -> Boolean,
    onOpen: (PeoplePage) -> Unit,
) {
    val admin = selfIsAdmin()
    AndroidCard(modifier = Modifier.countsLayout("PeopleCard")) {
        others().forEach { person ->
            val member = person.membership
            val name = person.profile?.name ?: stringResource(R.string.members_unnamed)
            AndroidRow(
                title = name,
                avatar = person.profile.faceOrTile(),
                subtitle =
                    stringResource(
                        R.string.people_role_and_devices,
                        stringResource(member.role.labelRes()),
                        pluralStringResource(
                            R.plurals.people_device_count,
                            member.activeDeviceCount.toInt(),
                            member.activeDeviceCount.toInt(),
                        ),
                    ),
                onClick = if (admin) ({ onOpen(PeoplePage.Person(member.id)) }) else null,
                icon = if (admin) RowIcon.CHEVRON else null,
            )
        }
        invites().forEach { entry ->
            when (entry) {
                is BridgeInviteEntry.Open -> {
                    InviteRow(invite = entry.invite, offline = offline, callbacks = inviteCallbacks)
                }

                is BridgeInviteEntry.Refused -> {
                    RefusedInviteRow(refused = entry.refused, callbacks = inviteCallbacks)
                }
            }
        }
        if (admin) {
            AndroidRow(
                title = stringResource(R.string.members_invite),
                action = true,
                leadingIcon = SymbolIcons.Add,
                onClick = callbacks.onInvite,
            )
        }
    }
}

/** This person's name, role, listening history and devices. */
@Composable
private fun YouCard(
    you: YouActions,
    me: () -> BridgeLibraryMember?,
    onOpenDevices: () -> Unit,
) {
    var renaming by rememberSaveable { mutableStateOf(false) }
    var choosingHistory by rememberSaveable { mutableStateOf(false) }
    val person = me()
    val profile = person?.profile
    AndroidCard(modifier = Modifier.countsLayout("YouCard")) {
        if (profile != null) {
            PictureRows(you = you, profile = profile)
            AndroidRow(
                title = stringResource(R.string.invite_name),
                subtitle = profile.name,
                onClick = { renaming = true },
                icon = RowIcon.EDIT,
            )
        }
        person?.let {
            AndroidRow(
                title = stringResource(R.string.people_role),
                subtitle = stringResource(it.membership.role.labelRes()),
            )
        }
        if (profile != null) {
            AndroidRow(
                title = stringResource(R.string.settings_history),
                subtitle = stringResource(profile.historySharing.labelRes()),
                onClick = { choosingHistory = true },
            )
        }
        person?.let { DevicesRow(it.membership, onOpenDevices) }
    }
    // The flags are read where the dialogs show, so that opening one runs the dialogs and not this card.
    YouDialogs(
        you = you,
        profile = me,
        renaming = { renaming },
        choosingHistory = { choosingHistory },
        onClose = {
            renaming = false
            choosingHistory = false
        },
    )
}

/** The row that opens this person's own devices, with how many there are. */
@Composable
private fun DevicesRow(
    member: BridgeMember,
    onOpen: () -> Unit,
) {
    AndroidRow(
        title = stringResource(R.string.people_devices),
        subtitle =
            pluralStringResource(
                R.plurals.people_device_count,
                member.activeDeviceCount.toInt(),
                member.activeDeviceCount.toInt(),
            ),
        onClick = onOpen,
        icon = RowIcon.CHEVRON,
        modifier = Modifier.countsLayout("DevicesRow"),
    )
}

/** The rename dialog, or the listening history dialog, when one is asked for. */
@Composable
private fun YouDialogs(
    you: YouActions,
    profile: () -> BridgeLibraryMember?,
    renaming: () -> Boolean,
    choosingHistory: () -> Boolean,
    onClose: () -> Unit,
) {
    if (renaming()) {
        profile()?.profile?.let { shown ->
            RenameDialog(
                target = RenameTarget.PROFILE,
                current = shown.name,
                errors = you.errors,
                rename = you.rename,
                onDismiss = onClose,
            )
        }
    }
    if (choosingHistory()) {
        profile()?.profile?.let { shown ->
            AndroidSettingsListeningHistory(
                current = shown.historySharing,
                onChoose = { chosen ->
                    onClose()
                    if (chosen != shown.historySharing) you.setHistory(chosen)
                },
                onDismiss = onClose,
            )
        }
    }
}

internal fun BridgeHistorySharing.labelRes(): Int =
    when (this) {
        BridgeHistorySharing.OFF -> R.string.settings_history_off
        BridgeHistorySharing.PRIVATE -> R.string.settings_history_private
        BridgeHistorySharing.HOUSEHOLD -> R.string.settings_history_household
    }

/** The page as a saveable string, which survives the screen being recreated. */
fun PeoplePage.key(): String =
    when (this) {
        PeoplePage.People -> "people"
        is PeoplePage.Person -> "person:$memberId"
        PeoplePage.Devices -> "devices"
    }

internal fun peoplePage(key: String): PeoplePage =
    when {
        key == "devices" -> PeoplePage.Devices
        key.startsWith("person:") -> PeoplePage.Person(key.removePrefix("person:"))
        else -> PeoplePage.People
    }
