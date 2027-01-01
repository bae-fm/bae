package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.settings.AndroidSettingsDevices
import fm.bae.app.ui.settings.AndroidSettingsPeople
import fm.bae.app.ui.settings.AndroidSettingsPerson
import fm.bae.app.ui.settings.InviteCallbacks
import fm.bae.app.ui.settings.MemberCallbacks
import fm.bae.app.ui.settings.NothingFails
import fm.bae.app.ui.settings.YouActions
import kotlinx.coroutines.Dispatchers
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeAdminChange
import uniffi.bae_bridge_settings.BridgeAdminChangeKind
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeFormerDevice
import uniffi.bae_bridge_settings.BridgeHistorySharing
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteEntry
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMemberRoleChange
import uniffi.bae_bridge_settings.BridgeMembersView
import uniffi.bae_bridge_settings.BridgeRefusedInvite
import uniffi.bae_bridge_shared.BridgeFormerDeviceState
import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneId

// The people the People and devices boards show: Ana reads the page, Ben is the other person, Dan is invited.

private const val ANA_ID = "00000000-0000-4000-8000-000000000001"
private const val BEN_ID = "00000000-0000-4000-8000-000000000002"
private const val DAN_ID = "00000000-0000-4000-8000-000000000003"

/** The People and devices page over [people], with [invites] this device has open. */
@Composable
internal fun PeoplePageScene(
    people: BridgeMembersView,
    selfIsAdmin: Boolean = true,
    invites: List<BridgeInvite> = emptyList(),
    refused: List<BridgeRefusedInvite> = emptyList(),
) = CompositionLocalProvider(LocalImageStore provides avatarStore(), LocalBugReports provides BugReports()) {
    AndroidSettingsPeople(
        you = YouActions(NothingFails, {}, {}, {}, {}),
        people = { people },
        selfIsAdmin = { selfIsAdmin },
        invites = { invites.map { BridgeInviteEntry.Open(it) } + refused.map { BridgeInviteEntry.Refused(it) } },
        adminChanges = { null },
        callbacks = memberCallbacks(),
        inviteCallbacks = InviteCallbacks({}, {}),
        error = { null },
        onOpen = {},
        onBack = {},
    )
}

/** The store that hands each person the picture the boards draw for them: the artwork seeded by their name. */
internal fun avatarStore() =
    ImageStore(
        fetchAvatarBytes = { person -> boardArtwork(avatarSeeds[person] ?: person) },
        dispatcher = Dispatchers.Unconfined,
    )

/** The names the boards seed their avatars' pictures with, by person. */
private val avatarSeeds = mapOf(ANA_ID to "Ines Hart", BEN_ID to "Oren Lusk", "ana" to "Ines Hart", "mara" to "Mara Quill")

/** [person]'s page, as an admin sees it, with the [adminChanges] this phone asked for. */
@Composable
internal fun PersonPageScene(
    person: BridgeLibraryMember,
    targetRole: BridgeMemberRole,
    adminChanges: List<BridgeAdminChange> = emptyList(),
) = AndroidSettingsPerson(
    member = { person.membership.copy(roleChange = BridgeMemberRoleChange(targetRole, enabled = true)) },
    name = { checkNotNull(person.profile).name },
    selfIsAdmin = { true },
    // Core answers whether there is a change; this fixture states it.
    adminChanges = { BridgeAdminChanges(adminChanges, any = adminChanges.isNotEmpty()) },
    callbacks = memberCallbacks(),
    error = { null },
    onBack = {},
)

/** [person]'s own devices. */
@Composable
internal fun DevicesPageScene(person: BridgeLibraryMember) =
    AndroidSettingsDevices(member = person.membership, callbacks = memberCallbacks(), error = null, onBack = {})

internal fun memberCallbacks() = MemberCallbacks({}, { _, _ -> }, { _, _ -> }, { _ -> }, {}, {})

/** Dan's open invite. */
internal fun danInvite(shown: BridgeInviteShown) = invitation("dan@example.com", shown, DAN_ID)

/** An open invite to [address]. */
internal fun invitation(
    address: String,
    shown: BridgeInviteShown,
    member: String = "00000000-0000-4000-8000-000000000004",
) = BridgeInvite(
    id = "invite-$address",
    member = member,
    label = address,
    labelInitials = address.take(1).uppercase(),
    role = BridgeMemberRole.MEMBER,
    madeAt = Instant.EPOCH,
    endsAt = Instant.EPOCH,
    access = BridgeMemberAccess.ProviderAccount(address),
    shown = shown,
    held = null,
)

/** Ana, who reads the page: this phone and a laptop, and two removed devices. */
internal fun ana(
    role: BridgeMemberRole = BridgeMemberRole.ADMIN,
    name: String = "Ana",
    history: BridgeHistorySharing = BridgeHistorySharing.PRIVATE,
    devices: List<BridgeActiveDevice> =
        listOf(
            BridgeActiveDevice(1uL, "Phone", isSelf = true, keepsLibrary = false, canRemove = false),
            BridgeActiveDevice(2uL, "Laptop", isSelf = false, keepsLibrary = false, canRemove = true),
        ),
    formerDevices: List<BridgeFormerDevice> = emptyList(),
    picture: Boolean = false,
): BridgeLibraryMember =
    person(ANA_ID, name, role, isSelf = true, devices = devices, history = history, formerDevices = formerDevices, picture = picture)

/** Ana's devices in a library that her Mac keeps: this phone, the Mac and a laptop. */
internal val anasDevicesWithTheMac =
    listOf(
        BridgeActiveDevice(1uL, "Phone", isSelf = true, keepsLibrary = false, canRemove = false),
        anasMac(),
        BridgeActiveDevice(2uL, "Laptop", isSelf = false, keepsLibrary = false, canRemove = true),
    )

/** Ana's Mac, which keeps the library, so that nobody can remove it. */
private fun anasMac() = BridgeActiveDevice(6uL, KeptLibrary.COMPUTER, isSelf = false, keepsLibrary = true, canRemove = false)

/** Ana as another admin sees her, while her Mac keeps the library: nobody can remove her. */
internal fun anaWhoseMacKeepsTheLibrary(): BridgeLibraryMember =
    person(
        id = ANA_ID,
        name = "Ana",
        role = BridgeMemberRole.ADMIN,
        isSelf = false,
        devices = listOf(anasMac(), BridgeActiveDevice(5uL, "Tablet", isSelf = false, keepsLibrary = false, canRemove = true)),
    ).let { it.copy(membership = it.membership.copy(canRemove = false, keepingComputer = KeptLibrary.COMPUTER)) }

/** An open member invite of a library that a computer keeps: it names no person, and Ana made it on December 31. */
internal fun openInvite(): BridgeInvite {
    val made = LocalDateTime.of(2026, 12, 31, 14, 14).atZone(ZoneId.systemDefault())
    return danInvite(waitingCode).copy(
        label = null,
        labelInitials = null,
        madeAt = made.toInstant(),
        endsAt = made.plusDays(7).toInstant(),
        access = BridgeMemberAccess.KeepingComputer,
    )
}

/** The two devices Ana's Your devices page lists under Removed devices. */
internal val removedDevices =
    listOf(
        BridgeFormerDevice(id = 3uL, name = "Old Phone", state = BridgeFormerDeviceState.REPLACED),
        BridgeFormerDevice(id = 4uL, name = "Tablet", state = BridgeFormerDeviceState.REMOVED),
    )

/**
 * The people the page lists as core reads them: [ana] reads the page and [ben] is the other person, two people with the
 * devices of both.
 */
internal fun anaAndBen(
    ana: BridgeLibraryMember = ana(),
    ben: BridgeLibraryMember = ben(),
) = BridgeMembersView(
    own = ana,
    others = listOf(ben),
    members = 2uL,
    devices = (ana.membership.activeDevices.size + ben.membership.activeDevices.size).toULong(),
)

/** Ben, who has one device, a tablet. */
internal fun ben(role: BridgeMemberRole = BridgeMemberRole.MEMBER): BridgeLibraryMember =
    person(
        id = BEN_ID,
        name = "Ben",
        role = role,
        isSelf = false,
        devices = listOf(BridgeActiveDevice(5uL, "Tablet", isSelf = false, keepsLibrary = false, canRemove = true)),
        picture = true,
    )

/** Ben on an S3 library, where a person is known by the access key they were given. */
internal fun benOnS3(): BridgeLibraryMember =
    ben().let { it.copy(membership = it.membership.copy(access = BridgeMemberAccess.S3AccessKey("AKIA4EXAMPLEBEN"))) }

private fun person(
    id: String,
    name: String,
    role: BridgeMemberRole,
    isSelf: Boolean,
    devices: List<BridgeActiveDevice>,
    history: BridgeHistorySharing = BridgeHistorySharing.PRIVATE,
    formerDevices: List<BridgeFormerDevice> = emptyList(),
    picture: Boolean = false,
): BridgeLibraryMember {
    val member: BridgeMember =
        PreviewData.member(id = id, role = role, isSelf = isSelf).copy(
            access = BridgeMemberAccess.ProviderAccount("$name@example.com"),
            activeDevices = devices,
            formerDevices = formerDevices,
            activeDeviceCount = devices.size.toUInt(),
            formerDeviceCount = formerDevices.size.toUInt(),
        )
    val shown = PreviewData.person(member)
    return shown.copy(
        profile =
            shown.profile?.copy(
                name = name,
                initials = name.take(1),
                historySharing = history,
                avatarVersion = if (picture) "1" else null,
            ),
    )
}

/**
 * An invite code with no S3 key, as long as one is: 69 characters, a version 3 QR code, which the boards draw at 127 dp.
 */
internal const val INVITE_CODE_WITHOUT_KEY = "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"

/** Dan's code, for which his request hasn't arrived. */
internal val waitingCode = BridgeInviteShown.Code(INVITE_CODE_WITHOUT_KEY, BridgeInviteProgress.Waiting)

/** The change that makes Ben an admin, in [state]. */
internal fun makeBenAdmin(state: BridgeAdminChangeState) =
    BridgeAdminChange(
        operation = 1,
        change = BridgeAdminChangeKind.SetRole(member = BEN_ID, memberName = "Ben", role = BridgeMemberRole.ADMIN),
        state = state,
    )
