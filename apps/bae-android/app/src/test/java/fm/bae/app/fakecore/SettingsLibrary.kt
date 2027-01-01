package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.RECEIVER_NAMES
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.creditLineNamed
import fm.bae.app.shots.RESTORE_CODE
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_playback.AirPlayCodePromptCallback
import uniffi.bae_bridge_playback.BridgeAirPlayCodeAnswer
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRequest
import uniffi.bae_bridge_playback.BridgeBrowsingFor
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeAddDevice
import uniffi.bae_bridge_settings.BridgeAddDeviceStatus
import uniffi.bae_bridge_settings.BridgeAdminChange
import uniffi.bae_bridge_settings.BridgeAdminChangeKind
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_settings.BridgeDeviceCutOff
import uniffi.bae_bridge_settings.BridgeDeviceRemoval
import uniffi.bae_bridge_settings.BridgeFormerDevice
import uniffi.bae_bridge_settings.BridgeHistorySharing
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeInviteLifetime
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteScreenHold
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeJoinRequest
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMemberRoleChange
import uniffi.bae_bridge_settings.BridgeMembersView
import uniffi.bae_bridge_settings.BridgeMembership
import uniffi.bae_bridge_settings.BridgeRatedItems
import uniffi.bae_bridge_settings.BridgeRatingSystem
import uniffi.bae_bridge_settings.BridgeRatingSystems
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_settings.NoHandle
import uniffi.bae_bridge_settings.RatingSystemsSubscription
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeFormerDeviceState
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow
import java.time.Instant

/** A library with cloud storage, one member, and the releases and receivers its settings show. */
internal object SettingsLibrary {
    const val ID = "settings-library"
    const val ACCESS_KEY = "fixture-access"
    const val PAIRING_ID = "fixture-pairing"
    const val INVITE_ID = "fixture-invite"
    const val LAPTOP_ID = 2uL

    fun device(
        storage: BridgeRecordedStorage =
            BridgeFixtures.recordedStorage().copy(access = BridgeMemberAccess.S3AccessKey(ACCESS_KEY)),
    ): FakeCoreState {
        val library = BridgeFixtures.library(ID, RUN_LIBRARY).copy(state = BridgeLibraryState.Openable(storage.location))
        return FakeCoreState(listOf(library)) { _, line -> handle(line, storage) }
    }

    private fun handle(
        line: AnswerLine,
        storage: BridgeRecordedStorage,
    ): FakeAppHandle {
        val settings = SettingsLibraryReads(line, checkNotNull(storage.access))
        val playback = SettingsPlayback(line, settings)
        val album = BridgeFixtures.album(RunLibrary.ALBUM_ID, TWELVE_DISC_ALBUM)
        val release =
            BridgePhoneReleaseRow(
                releaseId = RunLibrary.RELEASE_ID,
                title = album.title,
                artistLine = creditLineNamed("Artist"),
                totalSize = 388_000_000uL,
                place = BridgePhoneReleasePlace.InCloud,
                cover = null,
            )
        return FakeCoreState
            .withStartValues(
                FakeAppHandle(line, albumList = FakeAlbumList(listOf(album), line = line), settings = settings, playback = playback),
                recordedStorage = storage,
                config = BridgeFixtures.config(SettingsLibrary.ID).copy(loudness = BridgeLoudness.TRACK),
            ).also {
                it.sync().accessKeyStorage = settings.recordedStorage
                it.syncStatus.deliver(BridgeFixtures.syncStatus("core.sync.synced", BridgeSyncTone.SUCCESS))
                it.transfers().phoneReleases = FakePhoneReleases(line, listOf(release))
            }
    }
}

internal sealed interface SettingsCall {
    data class PauseBetweenSides(
        val enabled: Boolean,
    ) : SettingsCall

    data class Countdown(
        val value: BridgeSidePauseCountdown,
    ) : SettingsCall

    data class Loudness(
        val value: BridgeLoudness,
    ) : SettingsCall

    data class CacheLimit(
        val choice: BridgeCacheLimitChoice,
    ) : SettingsCall

    data class LibraryName(
        val name: String,
    ) : SettingsCall

    data class Acknowledge(
        val operation: Long,
    ) : SettingsCall

    data class RatingSystem(
        val items: BridgeRatedItems,
        val system: BridgeRatingSystem,
    ) : SettingsCall

    data class ProfileName(
        val name: String,
    ) : SettingsCall

    data class Avatar(
        val bytes: List<Byte>?,
    ) : SettingsCall

    data class HistorySharing(
        val value: BridgeHistorySharing,
    ) : SettingsCall

    data class EndPairing(
        val pairing: String,
    ) : SettingsCall

    data class Invite(
        val role: BridgeMemberRole,
        val access: BridgeInviteAccess,
        val lifetime: BridgeInviteLifetime,
    ) : SettingsCall

    data class CancelInvite(
        val id: String,
    ) : SettingsCall

    data class ApproveJoin(
        val request: BridgeJoinRequest,
    ) : SettingsCall

    data class DeclineJoin(
        val request: BridgeJoinRequest,
    ) : SettingsCall

    data class RemoveDevice(
        val device: ULong,
    ) : SettingsCall

    data class ConfirmCutOff(
        val device: ULong,
    ) : SettingsCall

    data class SetRole(
        val member: String,
        val role: BridgeMemberRole,
    ) : SettingsCall

    data class RemoveMember(
        val member: String,
    ) : SettingsCall

    data object AddDevice : SettingsCall

    data object RestoreCode : SettingsCall
}

/** A member with one removable device whose role the admin can change. */
internal fun otherMembership(
    id: String,
    role: BridgeMemberRole,
    access: BridgeMemberAccess,
    device: BridgeActiveDevice,
) = BridgeMember(
    id = id,
    role = role,
    access = access,
    isSelf = false,
    canRemove = true,
    keepingComputer = null,
    roleChange = role.availableChange(),
    activeDevices = listOf(device),
    formerDevices = emptyList(),
    activeDeviceCount = 1u,
    formerDeviceCount = 0u,
)

private fun BridgeMemberRole.availableChange(): BridgeMemberRoleChange =
    BridgeMemberRoleChange(
        role = if (this == BridgeMemberRole.ADMIN) BridgeMemberRole.MEMBER else BridgeMemberRole.ADMIN,
        enabled = true,
    )

private class AdminChangesAtPlace {
    val completed = linkedMapOf<Long, BridgeAdminChange>()
    val reads = Delivery<BridgeAdminChanges>()

    init {
        publish()
    }

    fun publish() {
        reads.publish(BridgeAdminChanges(completed.values.toList(), any = completed.isNotEmpty()))
    }
}

/**
 * One open read of the invite [id]. As core's live query, it hands on a value that differs from its last one, and
 * the first value after a failure whether or not it differs.
 */
private class OpenInviteRead(
    private val id: String,
    private val read: FakeOpenInviteSubscription,
) {
    private var owed = OweOnChange(read.pulls::deliver)

    fun owe(invite: BridgeInvite?) = owed.owe(invite?.takeIf { it.id == id })

    fun fail(error: BridgeException) {
        read.pulls.fail(error)
        owed = OweOnChange(read.pulls::deliver)
    }
}

/** The reads of the Settings pages and the changes their calls make to the library's state. */
internal class SettingsLibraryReads(
    private val line: AnswerLine,
    access: BridgeMemberAccess,
) : FakeSettings(line) {
    private val recorded = mutableListOf<SettingsCall>()
    val calls: List<SettingsCall> get() = synchronized(this) { recorded.toList() }

    private var person = PreviewData.person(PreviewData.member().copy(access = access))
    private var storage = BridgeFixtures.deviceStorage()
    private var ratings = BridgeRatingSystems(BridgeRatingSystem.STARS, BridgeRatingSystem.STARS, canChange = true)
    private var invite: BridgeInvite? = null
    private val openInviteReads = mutableListOf<OpenInviteRead>()
    private var inviteReadFailure: BridgeException? = null
    private val others = linkedMapOf<String, BridgeLibraryMember>()

    @Volatile
    var deviceRemoval = BridgeDeviceRemoval(instruction = null, offersCutOff = false)

    @Volatile
    var cutOffOutcome = BridgeDeviceCutOff.CONFIRMED

    private val storageReads = Delivery<uniffi.bae_bridge_settings.BridgeDeviceStorage>()
    private val nameReads = Delivery<String>()
    private val ratingReads = Delivery<BridgeRatingSystems>()
    private val viewReads = Delivery<BridgeMembersView>()
    private val inviteListReads = Delivery<List<BridgeInvite>>()
    private val changesByPlace = mutableMapOf<BridgeAdminChangePlace, AdminChangesAtPlace>()
    private val changePlaceByOperation = mutableMapOf<Long, AdminChangesAtPlace>()
    private var lastOperation = 0L

    init {
        publishPeople()
        storageReads.publish(storage)
        nameReads.publish(RUN_LIBRARY)
        ratingReads.publish(ratings)
        inviteListReads.publish(emptyList())
    }

    private fun publishPeople() {
        val members = listOf(person) + others.values
        viewReads.publish(
            BridgeMembersView(
                person,
                others.values.toList(),
                members.size.toULong(),
                members.sumOf { it.membership.activeDeviceCount.toULong() },
            ),
        )
    }

    fun giveMember(member: BridgeLibraryMember) =
        synchronized(this) {
            others[member.membership.id] = member
            publishPeople()
        }

    fun giveInvite(invite: BridgeInvite) =
        synchronized(this) {
            inviteReadFailure = null
            publishInvite(invite)
        }

    /** Fails each open read of an invite, and each one opened before the next [giveInvite], with [error]. */
    fun failInviteReads(error: BridgeException) =
        synchronized(this) {
            inviteReadFailure = error
            openInviteReads.forEach { it.fail(error) }
        }

    private fun publishInvite(invite: BridgeInvite?) {
        this.invite = invite
        inviteListReads.publish(listOfNotNull(invite))
        openInviteReads.forEach { it.owe(invite) }
    }

    private fun write(
        call: SettingsCall,
        change: () -> Unit = {},
    ): Unit =
        synchronized(this) {
            recorded += call
            change()
        }

    override suspend fun setPauseBetweenSides(enabled: Boolean) =
        write(SettingsCall.PauseBetweenSides(enabled)) { config.change { it.copy(pauseBetweenSides = enabled) } }

    override suspend fun setSidePauseCountdown(countdown: BridgeSidePauseCountdown) =
        write(SettingsCall.Countdown(countdown)) { config.change { it.copy(sidePauseCountdown = countdown) } }

    override suspend fun setLoudness(loudness: BridgeLoudness) =
        write(SettingsCall.Loudness(loudness)) { config.change { it.copy(loudness = loudness) } }

    override fun subscribeDeviceStorage() =
        synchronized(this) {
            FakeDeviceStorageSubscription(line).also { storageReads.add(it::deliver) }
        }

    override suspend fun setCacheLimit(choice: BridgeCacheLimitChoice) =
        write(SettingsCall.CacheLimit(choice)) {
            storage = storage.copy(cacheLimit = storage.cacheLimits.single { it.choice == choice })
            storageReads.publish(storage)
        }

    override fun subscribeLibraryName() =
        synchronized(this) {
            FakeLibraryNameSubscription(line).also { nameReads.add(it.pulls::deliver) }
        }

    override fun subscribeRatingSystems(): RatingSystemsSubscription =
        synchronized(this) {
            FakeRatingSystemsSubscription(line).also { ratingReads.add(it.pulls::deliver) }
        }

    override suspend fun renameLibrary(name: String) =
        write(SettingsCall.LibraryName(name)) {
            nameReads.publish(name)
            finishChange(BridgeAdminChangePlace.Library, BridgeAdminChangeKind.RenameLibrary(name))
        }

    override fun subscribeAdminChanges(place: BridgeAdminChangePlace) =
        synchronized(this) {
            FakeAdminChangesSubscription(line).also { changesAt(place).reads.add(it::deliver) }
        }

    private fun changesAt(place: BridgeAdminChangePlace) = changesByPlace.getOrPut(place) { AdminChangesAtPlace() }

    private fun finishChange(
        place: BridgeAdminChangePlace,
        change: BridgeAdminChangeKind,
    ) {
        val finished = BridgeAdminChange(++lastOperation, change, BridgeAdminChangeState.Done)
        val changes = changesAt(place)
        changes.completed[finished.operation] = finished
        changePlaceByOperation[finished.operation] = changes
        changes.publish()
    }

    override suspend fun acknowledgeAdminChange(operation: Long) =
        write(SettingsCall.Acknowledge(operation)) {
            val changes =
                changePlaceByOperation.remove(operation)
                    ?: throw BridgeException.Diagnostic(
                        BridgeErrorCategory.Internal,
                        "The device has no admin change with operation ID $operation.",
                    )
            changes.completed.remove(operation)
            changes.publish()
        }

    override suspend fun setRatingSystem(
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
    ) = write(SettingsCall.RatingSystem(items, system)) {
        ratings =
            when (items) {
                BridgeRatedItems.ALBUMS -> ratings.copy(albums = system)
                BridgeRatedItems.TRACKS -> ratings.copy(tracks = system)
            }
        ratingReads.publish(ratings)
    }

    override suspend fun generateRestoreCode() = RESTORE_CODE.also { write(SettingsCall.RestoreCode) }

    override fun subscribeMembersView() =
        synchronized(this) {
            FakePeopleSubscription(line).also { viewReads.add(it.pulls::deliver) }
        }

    override fun subscribeMembers() =
        synchronized(this) {
            FakeMembersSubscription(line).also { read ->
                val owed = OweOnChange(read.pulls::deliver)
                viewReads.add { view ->
                    owed.owe(BridgeMembership((listOfNotNull(view.own) + view.others).map { it.membership }, selfIsAdmin = true))
                }
            }
        }

    override fun subscribeMember(member: String) =
        synchronized(this) {
            super.subscribeMember(member).also { read ->
                val owed = OweOnChange(read.pulls::deliver)
                viewReads.add { view -> owed.owe((listOfNotNull(view.own) + view.others).find { it.membership.id == member }) }
            }
        }

    override suspend fun setMemberRole(
        member: String,
        role: BridgeMemberRole,
    ) = write(SettingsCall.SetRole(member, role)) {
        val previous = others.getValue(member)
        others[member] = previous.copy(membership = previous.membership.copy(role = role, roleChange = role.availableChange()))
        publishPeople()
        finishChange(BridgeAdminChangePlace.Member(member), BridgeAdminChangeKind.SetRole(member, previous.profile?.name, role))
    }

    override suspend fun removeMember(member: String) =
        write(SettingsCall.RemoveMember(member)) {
            val removed = checkNotNull(others.remove(member))
            publishPeople()
            finishChange(BridgeAdminChangePlace.Members, BridgeAdminChangeKind.RemoveMember(member, removed.profile?.name))
        }

    override suspend fun removeDevice(device: ULong): BridgeDeviceRemoval {
        write(SettingsCall.RemoveDevice(device))
        return deviceRemoval
    }

    /** Delivers the membership and admin change reads once the removal has reached the library. */
    fun finishLaptopRemoval() =
        synchronized(this) {
            val active = person.membership.activeDevices
            val laptop = active.single { it.id == SettingsLibrary.LAPTOP_ID }
            val former = person.membership.formerDevices + BridgeFormerDevice(laptop.id, laptop.name, BridgeFormerDeviceState.REMOVED)
            person =
                person.copy(
                    membership =
                        person.membership.copy(
                            activeDevices = active - laptop,
                            activeDeviceCount = (active.size - 1).toUInt(),
                            formerDevices = former,
                            formerDeviceCount = former.size.toUInt(),
                        ),
                )
            publishPeople()
            finishChange(BridgeAdminChangePlace.Members, BridgeAdminChangeKind.RemoveDevice(laptop.id, laptop.name))
        }

    override suspend fun confirmDeviceCutOff(device: ULong): BridgeDeviceCutOff {
        write(SettingsCall.ConfirmCutOff(device))
        return cutOffOutcome
    }

    override suspend fun renameProfile(name: String) =
        write(SettingsCall.ProfileName(name)) {
            val profile = checkNotNull(person.profile)
            person = person.copy(profile = profile.copy(name = name, initials = name.split(' ').joinToString("") { it.take(1) }))
            publishPeople()
        }

    override suspend fun setHistorySharing(sharing: BridgeHistorySharing) =
        write(SettingsCall.HistorySharing(sharing)) {
            person = person.copy(profile = checkNotNull(person.profile).copy(historySharing = sharing))
            publishPeople()
        }

    private var avatar: ByteArray? = null
    private var avatarVersion = 0uL

    override suspend fun setAvatar(bytes: ByteArray?) =
        write(SettingsCall.Avatar(bytes?.toList())) {
            avatar = bytes
            val version = bytes?.let { (++avatarVersion).toString() }
            person = person.copy(profile = checkNotNull(person.profile).copy(avatarVersion = version))
            publishPeople()
        }

    override suspend fun avatar(member: String): ByteArray? =
        synchronized(this) {
            check(member == person.membership.id)
            avatar
        }

    override suspend fun addDevice() =
        BridgeAddDevice(SettingsLibrary.PAIRING_ID, "CVP1 TEST", "CVP1-TEST").also { write(SettingsCall.AddDevice) }

    override fun followAddDevice(pairing: String) =
        FakeAddDeviceStatusSubscription(line).also {
            check(pairing == SettingsLibrary.PAIRING_ID)
            it.pulls.deliver(BridgeAddDeviceStatus.Waiting(null))
        }

    override suspend fun endAddDevice(pairing: String) =
        write(SettingsCall.EndPairing(pairing)) {
            check(pairing == SettingsLibrary.PAIRING_ID)
        }

    override fun subscribeInvites() =
        synchronized(this) {
            FakeInvitesSubscription(line).also { read -> inviteListReads.add { read.deliver(it) } }
        }

    override fun subscribeWaitingJoinRequest(closed: List<String>) =
        synchronized(this) {
            super.subscribeWaitingJoinRequest(closed).also { read ->
                val owed = OweOnChange(read.pulls::deliver)
                inviteListReads.add { invites ->
                    owed.owe(
                        invites.firstOrNull {
                            it.id !in closed && (it.shown as? BridgeInviteShown.Code)?.progress is BridgeInviteProgress.Deciding
                        },
                    )
                }
            }
        }

    override fun subscribeInvite(invite: String) =
        synchronized(this) {
            FakeOpenInviteSubscription(line).also { read ->
                val open = OpenInviteRead(invite, read)
                openInviteReads += open
                val failure = inviteReadFailure
                if (failure == null) open.owe(this.invite) else open.fail(failure)
            }
        }

    override suspend fun approveJoinRequest(request: BridgeJoinRequest) =
        write(SettingsCall.ApproveJoin(request)) {
            val pending = checkNotNull(invite)
            val info = request.info()
            check(info.invite == pending.id)
            val member =
                otherMembership(
                    info.member,
                    BridgeMemberRole.MEMBER,
                    pending.access,
                    BridgeActiveDevice(id = 10uL, name = info.deviceName, isSelf = false, keepsLibrary = false, canRemove = true),
                )
            publishInvite(null)
            others[info.member] = BridgeLibraryMember(profile = null, membership = member)
            publishPeople()
            finishChange(BridgeAdminChangePlace.Members, BridgeAdminChangeKind.Approve(info.member, info.name))
        }

    override suspend fun declineJoinRequest(request: BridgeJoinRequest) =
        write(SettingsCall.DeclineJoin(request)) {
            check(request.info().invite == invite?.id)
            publishInvite(null)
        }

    override suspend fun inviteMember(
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ): String {
        write(SettingsCall.Invite(role, access, lifetime)) {
            check(access == BridgeInviteAccess.HeldS3AccessKey)
            val created =
                BridgeInvite(
                    id = SettingsLibrary.INVITE_ID,
                    member = "fixture-invited-member",
                    label = SettingsLibrary.ACCESS_KEY,
                    labelInitials = "FA",
                    role = BridgeMemberRole.MEMBER,
                    madeAt = Instant.EPOCH,
                    endsAt = Instant.EPOCH,
                    access = BridgeMemberAccess.S3AccessKey(SettingsLibrary.ACCESS_KEY),
                    shown = BridgeInviteShown.Code("CVI1 TEST", BridgeInviteProgress.Waiting),
                    held = null,
                )
            publishInvite(created)
        }
        return SettingsLibrary.INVITE_ID
    }

    override suspend fun cancelInvite(invite: String) =
        write(SettingsCall.CancelInvite(invite)) {
            check(this.invite?.id == invite)
            publishInvite(null)
        }

    override fun holdInviteScreenSync() =
        object : BridgeInviteScreenHold(NoHandle) {
            override fun release() {}

            override fun close() {}
        }
}

private class FakeRatingSystemsSubscription(
    line: AnswerLine,
) : RatingSystemsSubscription(NoHandle) {
    val pulls = PullChannel<BridgeRatingSystems>(line)

    override suspend fun next() = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

internal sealed interface CastDiscoveryCall {
    data class Start(
        val asker: BridgeBrowsingFor,
    ) : CastDiscoveryCall

    data class Stop(
        val asker: BridgeBrowsingFor,
    ) : CastDiscoveryCall
}

internal class SettingsPlayback(
    private val line: AnswerLine,
    private val settings: SettingsLibraryReads,
) : FakePlayback(line) {
    private val receivers = FakeCastReceiversSubscription(line)
    private val listsNothing = FakeCastPickerListsNothingSubscription(line)
    private val enabled = mutableListOf<Boolean>()
    private val formats = mutableListOf<BridgeCastTranscodeFormat>()
    private val discovery = mutableListOf<CastDiscoveryCall>()
    private val codeRequests = mutableMapOf<String, List<BridgeAirPlayCodeRequest>>()
    private val entered = mutableListOf<String>()
    val discoveryCalls get() = synchronized(this) { discovery.toList() }

    /** The codes the person entered for the receivers' requests, in order. */
    val codesEntered get() = synchronized(this) { entered.toList() }
    val enabledCalls get() = synchronized(this) { enabled.toList() }
    val formatCalls get() = synchronized(this) { formats.toList() }

    /** The receiver [deviceId] asks for each of [requests], in order, while a cast to it connects. */
    fun askForCodes(
        deviceId: String,
        vararg requests: BridgeAirPlayCodeRequest,
    ) = synchronized(this) { codeRequests[deviceId] = requests.toList() }

    /**
     * Asks [prompt] for each code the receiver wants, each request and then the call's answer on a turn of the line.
     * A receiver that asks for none has no answer faked.
     */
    override suspend fun castTo(
        deviceId: String,
        prompt: AirPlayCodePromptCallback,
    ) {
        val requests = synchronized(this) { codeRequests[deviceId] } ?: return super.castTo(deviceId, prompt)
        for (request in requests) {
            line.answerCall("castTo", listOf(deviceId)) {}
            when (val answer = prompt.code(request)) {
                is BridgeAirPlayCodeAnswer.Entered -> synchronized(this) { entered += answer.code }
                BridgeAirPlayCodeAnswer.Cancelled -> throw BridgeException.Cancelled()
            }
        }
        line.answerCall("castTo", listOf(deviceId)) {}
    }

    override fun subscribeCastReceivers() = receivers

    override fun subscribeCastPickerListsNothing() = listsNothing

    override suspend fun setCastEnabled(enabled: Boolean) =
        synchronized(this) {
            this.enabled += enabled
            settings.config.change { it.copy(castEnabled = enabled) }
        }

    override suspend fun setCastTranscodeFormat(format: BridgeCastTranscodeFormat) =
        synchronized(this) {
            formats += format
            settings.config.change { it.copy(castTranscodeFormat = format) }
        }

    override fun startCastDiscovery(asker: BridgeBrowsingFor) =
        synchronized(this) {
            discovery += CastDiscoveryCall.Start(asker)
            receivers.deliver(
                BridgeFixtures.listedReceivers(
                    found =
                        RECEIVER_NAMES.mapIndexed {
                            index,
                            name,
                            ->
                            BridgeFixtures.castReceiver("receiver-$index", name)
                        },
                ),
            )
            listsNothing.deliver(false)
        }

    override fun stopCastDiscovery(asker: BridgeBrowsingFor) =
        synchronized(this) {
            discovery += CastDiscoveryCall.Stop(asker)
            receivers.deliver(emptyList())
            listsNothing.deliver(true)
        }
}
