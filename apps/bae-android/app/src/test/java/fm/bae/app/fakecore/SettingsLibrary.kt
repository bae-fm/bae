package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.RECEIVER_NAMES
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.creditLineNamed
import fm.bae.app.shots.RESTORE_CODE
import fm.bae.app.ui.PreviewData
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
import uniffi.bae_bridge_shared.BridgeFormerDeviceState
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown
import uniffi.bae_bridge_shared.BridgeSyncStatusWord
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow

/** A library with S3 storage, one member, and the releases and receivers its settings show. */
internal object SettingsLibrary {
    const val ID = "settings-library"
    const val ACCESS_KEY = "fixture-access"
    const val PAIRING_ID = "fixture-pairing"
    const val INVITE_ID = "fixture-invite"
    const val RENAME_OPERATION = 1L

    fun device(
        storage: BridgeRecordedStorage =
            BridgeFixtures.recordedStorage().copy(access = BridgeMemberAccess.S3AccessKey(ACCESS_KEY)),
    ) = FakeCoreState(listOf(BridgeFixtures.library(ID, RUN_LIBRARY))) { _, line -> handle(line, storage) }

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
                place = BridgePhoneReleasePlace.IN_CLOUD,
                cover = null,
            )
        return FakeCoreState
            .withStartValues(
                FakeAppHandle(line, albumList = FakeAlbumList(listOf(album), line = line), settings = settings, playback = playback),
                recordedStorage = storage,
                config = BridgeFixtures.config(SettingsLibrary.ID).copy(loudness = BridgeLoudness.TRACK),
            ).also {
                it.sync().accessKeyStorage = settings.recordedStorage
                it.syncStatus.deliver(BridgeFixtures.syncStatus(BridgeSyncStatusWord.SYNCED, "core.sync.synced", BridgeSyncTone.SUCCESS))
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
    private val libraryChanges = Delivery<BridgeAdminChanges>()
    private val memberChanges = mutableMapOf<BridgeAdminChangePlace, Delivery<BridgeAdminChanges>>()
    private val finishedMemberChanges = mutableMapOf<BridgeAdminChangePlace, List<BridgeAdminChange>>()
    private var nextOperation = SettingsLibrary.RENAME_OPERATION + 1

    init {
        publishPeople()
        storageReads.publish(storage)
        nameReads.publish(RUN_LIBRARY)
        ratingReads.publish(ratings)
        inviteListReads.publish(emptyList())
        libraryChanges.publish(BridgeAdminChanges(emptyList(), any = false))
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

    fun giveInvite(invite: BridgeInvite) = synchronized(this) { publishInvite(invite) }

    private fun publishInvite(invite: BridgeInvite?) {
        this.invite = invite
        inviteListReads.publish(listOfNotNull(invite))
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
            val change =
                BridgeAdminChange(SettingsLibrary.RENAME_OPERATION, BridgeAdminChangeKind.RenameLibrary(name), BridgeAdminChangeState.Done)
            libraryChanges.publish(BridgeAdminChanges(listOf(change), any = true))
        }

    override fun subscribeAdminChanges(place: BridgeAdminChangePlace) =
        synchronized(this) {
            FakeAdminChangesSubscription(line).also {
                when (place) {
                    BridgeAdminChangePlace.Library -> libraryChanges.add(it::deliver)
                    else -> changesAt(place).add(it::deliver)
                }
            }
        }

    private fun changesAt(place: BridgeAdminChangePlace): Delivery<BridgeAdminChanges> =
        memberChanges.getOrPut(place) {
            Delivery<BridgeAdminChanges>().also { it.publish(BridgeAdminChanges(emptyList(), any = false)) }
        }

    private fun finishChange(
        place: BridgeAdminChangePlace,
        kind: BridgeAdminChangeKind,
    ) {
        val change = BridgeAdminChange(nextOperation++, kind, BridgeAdminChangeState.Done)
        val finished = finishedMemberChanges[place].orEmpty() + change
        finishedMemberChanges[place] = finished
        changesAt(place).publish(BridgeAdminChanges(finished, any = true))
    }

    override suspend fun acknowledgeAdminChange(operation: Long) =
        write(SettingsCall.Acknowledge(operation)) {
            check(operation == SettingsLibrary.RENAME_OPERATION)
            libraryChanges.publish(BridgeAdminChanges(emptyList(), any = false))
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
        val nextRole = if (role == BridgeMemberRole.ADMIN) BridgeMemberRole.MEMBER else BridgeMemberRole.ADMIN
        others[member] =
            previous.copy(membership = previous.membership.copy(role = role, roleChange = BridgeMemberRoleChange(nextRole, true)))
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
    fun finishDeviceRemoval(device: ULong) =
        synchronized(this) {
            val owner = (listOf(person) + others.values).single { member -> member.membership.activeDevices.any { it.id == device } }
            val active = owner.membership.activeDevices
            val removed = active.single { it.id == device }
            val former = owner.membership.formerDevices + BridgeFormerDevice(device, removed.name, BridgeFormerDeviceState.REMOVED)
            val changed =
                owner.copy(
                    membership =
                        owner.membership.copy(
                            activeDevices = active - removed,
                            activeDeviceCount = (active.size - 1).toUInt(),
                            formerDevices = former,
                            formerDeviceCount = former.size.toUInt(),
                        ),
                )
            if (owner.membership.isSelf) person = changed else others[owner.membership.id] = changed
            publishPeople()
            finishChange(BridgeAdminChangePlace.Members, BridgeAdminChangeKind.RemoveDevice(device, removed.name))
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
                val owed = OweOnChange(read.pulls::deliver)
                inviteListReads.add { current -> owed.owe(current.singleOrNull { it.id == invite }) }
            }
        }

    override suspend fun approveJoinRequest(request: BridgeJoinRequest) =
        write(SettingsCall.ApproveJoin(request)) {
            val pending = checkNotNull(invite)
            val info = request.info()
            check(info.invite == pending.id)
            publishInvite(null)
            val member =
                PreviewData.member(id = info.member, role = BridgeMemberRole.MEMBER, isSelf = false).copy(
                    access = pending.access,
                    roleChange = BridgeMemberRoleChange(BridgeMemberRole.ADMIN, true),
                    activeDevices = listOf(BridgeActiveDevice(id = 10uL, name = info.deviceName, isSelf = false, canRemove = true)),
                    formerDevices = emptyList(),
                    activeDeviceCount = 1u,
                    formerDeviceCount = 0u,
                )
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
    line: AnswerLine,
    private val settings: SettingsLibraryReads,
) : FakePlayback(line) {
    private val receivers = FakeCastReceiversSubscription(line)
    private val listsNothing = FakeCastPickerListsNothingSubscription(line)
    private val enabled = mutableListOf<Boolean>()
    private val formats = mutableListOf<BridgeCastTranscodeFormat>()
    private val discovery = mutableListOf<CastDiscoveryCall>()
    val discoveryCalls get() = synchronized(this) { discovery.toList() }
    val enabledCalls get() = synchronized(this) { enabled.toList() }
    val formatCalls get() = synchronized(this) { formats.toList() }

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
