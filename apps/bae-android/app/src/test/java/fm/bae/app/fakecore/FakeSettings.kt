package fm.bae.app.fakecore

import uniffi.bae_bridge_settings.AddDeviceStatusSubscription
import uniffi.bae_bridge_settings.AdminChangesSubscription
import uniffi.bae_bridge_settings.BeforeResetDeletionStream
import uniffi.bae_bridge_settings.BridgeAddDevice
import uniffi.bae_bridge_settings.BridgeAddDeviceRequest
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeAlbumHeadDetail
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_settings.BridgeCatalogService
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeDeviceCutOff
import uniffi.bae_bridge_settings.BridgeDeviceRemoval
import uniffi.bae_bridge_settings.BridgeHistorySharing
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeInviteLifetime
import uniffi.bae_bridge_settings.BridgeInviteScreenHold
import uniffi.bae_bridge_settings.BridgeJoinRequest
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMembersView
import uniffi.bae_bridge_settings.BridgeMembership
import uniffi.bae_bridge_settings.BridgeRatedItems
import uniffi.bae_bridge_settings.BridgeRatingSystem
import uniffi.bae_bridge_settings.BridgeRatingTarget
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_settings.BridgeRestoreCodeShare
import uniffi.bae_bridge_settings.BridgeSaveFilenamePiece
import uniffi.bae_bridge_settings.BridgeSaveFolderPiece
import uniffi.bae_bridge_settings.BridgeSavePresetWrite
import uniffi.bae_bridge_settings.BridgeSaveQuality
import uniffi.bae_bridge_settings.BridgeSaving
import uniffi.bae_bridge_settings.BridgeSettings
import uniffi.bae_bridge_settings.BridgeStoreKeyState
import uniffi.bae_bridge_settings.ConfigSubscription
import uniffi.bae_bridge_settings.DeviceStorageSubscription
import uniffi.bae_bridge_settings.InvitesSubscription
import uniffi.bae_bridge_settings.LibraryNameSubscription
import uniffi.bae_bridge_settings.MembersSubscription
import uniffi.bae_bridge_settings.MembersViewSubscription
import uniffi.bae_bridge_settings.NoHandle
import uniffi.bae_bridge_settings.OpenInviteSubscription
import uniffi.bae_bridge_settings.RatingSystemsSubscription
import uniffi.bae_bridge_settings.RecordedStorageSubscription
import uniffi.bae_bridge_settings.SaveChoiceSubscription
import uniffi.bae_bridge_settings.SavePresetSubscription
import uniffi.bae_bridge_settings.SavingSubscription
import uniffi.bae_bridge_shared.BridgeImportDestination
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown
import uniffi.bae_bridge_shared.BridgeStars

/** A rating write the app made to the fake core, with its arguments. */
internal sealed interface RatingCall {
    data class Rate(
        val albumId: String,
        val stars: BridgeStars?,
    ) : RatingCall

    data class Heart(
        val albumId: String,
        val hearted: Boolean,
    ) : RatingCall
}

/**
 * The settings calls of the test library: the settings and members a test delivers to. A call no test fakes fails with
 * [unfaked].
 */
internal open class FakeSettings(
    private val line: AnswerLine? = null,
) : BridgeSettings(NoHandle) {
    val recordedStorage = FakeRecordedStorageSubscription(line)

    override fun subscribeRecordedStorage(): RecordedStorageSubscription = recordedStorage

    override fun subscribeSaving(): SavingSubscription = unfaked("subscribeSaving")

    override suspend fun getSaving(): BridgeSaving = unfaked("getSaving")

    override suspend fun getRecordedStorage(): BridgeRecordedStorage = unfaked("getRecordedStorage")

    override suspend fun setLibraryLanguages(languages: List<String>) = unfaked("setLibraryLanguages")

    /** The settings the handle answers, which a test delivers to. */
    val config = FakeConfigSubscription(line)

    override fun subscribeConfig(): ConfigSubscription = config

    override fun subscribeSavePreset(id: String): SavePresetSubscription = unfaked("subscribeSavePreset")

    override fun subscribeSaveChoice(selected: String): SaveChoiceSubscription = unfaked("subscribeSaveChoice")

    override suspend fun getConfig(): BridgeConfig = unfaked("getConfig")

    override fun subscribeDeviceStorage(): DeviceStorageSubscription = unfaked("subscribeDeviceStorage")

    override suspend fun clearCache(): Unit = unfaked("clearCache")

    override suspend fun deleteDataFromBeforeReset(): Unit = unfaked("deleteDataFromBeforeReset")

    override fun feedBeforeResetDeletion(): BeforeResetDeletionStream = FakeBeforeResetDeletionStream()

    override suspend fun generateRestoreCode(): BridgeRestoreCodeShare = unfaked("generateRestoreCode")

    override suspend fun addDevice(): BridgeAddDevice = unfaked("addDevice")

    override suspend fun setSaveCoverFile(on: Boolean) {
        unfaked("setSaveCoverFile")
    }

    override suspend fun setSaveEmbedCover(on: Boolean) {
        unfaked("setSaveEmbedCover")
    }

    override suspend fun setSaveLoudnessTags(on: Boolean) {
        unfaked("setSaveLoudnessTags")
    }

    override suspend fun setFolderPieces(pieces: List<BridgeSaveFolderPiece>) {
        unfaked("setFolderPieces")
    }

    override suspend fun setFilenamePieces(pieces: List<BridgeSaveFilenamePiece>) {
        unfaked("setFilenamePieces")
    }

    override suspend fun renameLibrary(name: String) {
        unfaked("renameLibrary")
    }

    override suspend fun setIdentifyAutomatically(enabled: Boolean) {
        unfaked("setIdentifyAutomatically")
    }

    override suspend fun setImportDestination(destination: BridgeImportDestination) {
        unfaked("setImportDestination")
    }

    override suspend fun setImportWhenIdentified(enabled: Boolean) {
        unfaked("setImportWhenIdentified")
    }

    override suspend fun setLibraryFullWidth(enabled: Boolean) {
        unfaked("setLibraryFullWidth")
    }

    override suspend fun setAlbumHeadDetail(detail: BridgeAlbumHeadDetail) {
        unfaked("setAlbumHeadDetail")
    }

    override suspend fun setCacheLimit(choice: BridgeCacheLimitChoice): Unit = unfaked("setCacheLimit")

    /** The values of "Ask before unpinning" the app has set, in order. */
    val askBeforeUnpinningCalls: List<Boolean> get() = synchronized(askBeforeUnpinning) { askBeforeUnpinning.toList() }
    private val askBeforeUnpinning = mutableListOf<Boolean>()

    /** The counts of pins at once the app has set, in order. */
    val maxConcurrentDownloadsCalls: List<UInt> get() = synchronized(maxConcurrentDownloads) { maxConcurrentDownloads.toList() }
    private val maxConcurrentDownloads = mutableListOf<UInt>()

    override suspend fun setAskBeforeUnpinning(enabled: Boolean) {
        synchronized(askBeforeUnpinning) { askBeforeUnpinning += enabled }
        config.change { it.copy(askBeforeUnpinning = enabled) }
    }

    override suspend fun setMaxConcurrentDownloads(n: UInt) {
        synchronized(maxConcurrentDownloads) { maxConcurrentDownloads += n }
        config.change { it.copy(maxConcurrentDownloads = n) }
    }

    override suspend fun setMaxConcurrentUploads(n: UInt) {
        unfaked("setMaxConcurrentUploads")
    }

    override suspend fun setMetadataSourceEnabled(
        source: BridgeLookupCatalog,
        service: BridgeCatalogService,
        enabled: Boolean,
    ) {
        unfaked("setMetadataSourceEnabled")
    }

    override suspend fun setMetadataSourceFirst(
        source: BridgeLookupCatalog,
        service: BridgeCatalogService,
    ) {
        unfaked("setMetadataSourceFirst")
    }

    override suspend fun setLoudness(loudness: BridgeLoudness) {
        unfaked("setLoudness")
    }

    override suspend fun setPauseBetweenSides(enabled: Boolean) {
        unfaked("setPauseBetweenSides")
    }

    override suspend fun addNewSavePreset(zeroDigit: String): String = unfaked("addNewSavePreset")

    override suspend fun renameSavePreset(
        id: String,
        name: String,
    ): BridgeSavePresetWrite = unfaked("renameSavePreset")

    override suspend fun changeSavePresetQuality(
        id: String,
        quality: BridgeSaveQuality,
    ) {
        unfaked("changeSavePresetQuality")
    }

    override suspend fun deleteSavePreset(id: String) {
        unfaked("deleteSavePreset")
    }

    override suspend fun setShowRemainingTime(enabled: Boolean) {
        unfaked("setShowRemainingTime")
    }

    override suspend fun setSidePauseCountdown(countdown: BridgeSidePauseCountdown) {
        unfaked("setSidePauseCountdown")
    }

    /** This device holds the library's keys. */
    override fun storeKeyState(): BridgeStoreKeyState = BridgeStoreKeyState.AVAILABLE

    override suspend fun unlockStoreKey() {
        unfaked("unlockStoreKey")
    }

    override suspend fun approveAddDevice(request: BridgeAddDeviceRequest) {
        unfaked("approveAddDevice")
    }

    override suspend fun declineAddDevice(request: BridgeAddDeviceRequest) {
        unfaked("declineAddDevice")
    }

    override suspend fun endAddDevice(pairing: String) {
        unfaked("endAddDevice")
    }

    override suspend fun approveJoinRequest(request: BridgeJoinRequest) {
        unfaked("approveJoinRequest")
    }

    override suspend fun cancelInvite(invite: String) {
        unfaked("cancelInvite")
    }

    override suspend fun declineJoinRequest(request: BridgeJoinRequest) {
        unfaked("declineJoinRequest")
    }

    override suspend fun inviteMember(
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ): String = unfaked("inviteMember")

    override fun holdInviteScreenSync(): BridgeInviteScreenHold = unfaked("holdInviteScreenSync")

    /** The people reads the app opened, newest last, which a test delivers to. */
    val peopleReads = mutableListOf<FakePeopleSubscription>()

    /** The people the library has, which each people read answers first; none until a test sets it. */
    var membersView: BridgeMembersView? = null

    /** The membership the library has, which each members read answers first; none until a test sets it. */
    var membership: BridgeMembership? = null

    override fun subscribeMembersView(): MembersViewSubscription =
        FakePeopleSubscription(line).also {
            peopleReads += it
            membersView?.let(it.pulls::deliver)
        }

    /** The person subscriptions that `subscribeMember` opened, which a test delivers to. */
    val persons = mutableListOf<Pair<String, FakePersonSubscription>>()

    override fun subscribeMember(member: String) = FakePersonSubscription(line).also { persons += member to it }

    override suspend fun removeDevice(device: ULong): BridgeDeviceRemoval = unfaked("removeDevice")

    override suspend fun confirmDeviceCutOff(device: ULong): BridgeDeviceCutOff = unfaked("confirmDeviceCutOff")

    override suspend fun removeMember(member: String) {
        unfaked("removeMember")
    }

    override suspend fun setMemberRole(
        member: String,
        role: BridgeMemberRole,
    ) {
        unfaked("setMemberRole")
    }

    /** This device's open invites the handle answers, which a test delivers to. */
    val invites = FakeInvitesSubscription(line)

    override fun subscribeInvites(): InvitesSubscription = invites

    /** The reads of the waiting join request the app opened, each with the invites it left out, newest last. */
    val waitingRequests = mutableListOf<Pair<List<String>, FakeOpenInviteSubscription>>()

    override fun subscribeWaitingJoinRequest(closed: List<String>) =
        FakeOpenInviteSubscription(line).also { waitingRequests += closed to it }

    /** The reads of one invite the app opened, each with its invite id, newest last. */
    val inviteReads = mutableListOf<Pair<String, FakeOpenInviteSubscription>>()

    override fun subscribeInvite(invite: String): OpenInviteSubscription =
        FakeOpenInviteSubscription(line).also {
            inviteReads +=
                invite to it
        }

    /** The admin changes the handle answers, which a test delivers to. */
    val adminChanges = FakeAdminChangesSubscription(line)

    /** The places whose admin changes the app read, in order. */
    val adminChangePlaces = mutableListOf<BridgeAdminChangePlace>()

    override fun subscribeAdminChanges(place: BridgeAdminChangePlace): AdminChangesSubscription =
        adminChanges.also { adminChangePlaces += place }

    override suspend fun dismissRefusedInvite(operation: Long) {
        unfaked("dismissRefusedInvite")
    }

    override suspend fun acknowledgeAdminChange(operation: Long) {
        unfaked("acknowledgeAdminChange")
    }

    override fun subscribeMembers(): MembersSubscription =
        FakeMembersSubscription(line).also { read -> membership?.let(read.pulls::deliver) }

    override fun followAddDevice(pairing: String): AddDeviceStatusSubscription = unfaked("followAddDevice")

    override suspend fun avatar(member: String): ByteArray? = unfaked("avatar")

    override suspend fun libraryName(): String = unfaked("libraryName")

    override suspend fun renameProfile(name: String) {
        unfaked("renameProfile")
    }

    override suspend fun setAvatar(bytes: ByteArray?) {
        unfaked("setAvatar")
    }

    override suspend fun setHistorySharing(sharing: BridgeHistorySharing) {
        unfaked("setHistorySharing")
    }

    private val recordedRatings = mutableListOf<RatingCall>()

    /** The rating writes the app made, in the order they reached the fake. */
    val ratingCalls: List<RatingCall> get() = synchronized(recordedRatings) { recordedRatings.toList() }

    /** The albums area, whose album pages a rating write changes. */
    internal var albums: FakeAlbums? = null

    private fun albumOf(target: BridgeRatingTarget): String =
        (target as? BridgeRatingTarget.Album)?.id ?: unfaked("a rating write of $target, which is no album's")

    override suspend fun setRating(
        target: BridgeRatingTarget,
        stars: BridgeStars?,
    ) {
        val albumId = albumOf(target)
        synchronized(recordedRatings) { recordedRatings += RatingCall.Rate(albumId, stars) }
        val pages = checkNotNull(albums) { "the fake settings have no albums to rate" }
        pages.model(albumId).rate(stars)
        pages.changed()
    }

    override fun subscribeLibraryName(): LibraryNameSubscription = unfaked("subscribeLibraryName")

    override fun subscribeRatingSystems(): RatingSystemsSubscription = unfaked("subscribeRatingSystems")

    override suspend fun setHearted(
        target: BridgeRatingTarget,
        hearted: Boolean,
    ) {
        val albumId = albumOf(target)
        synchronized(recordedRatings) { recordedRatings += RatingCall.Heart(albumId, hearted) }
        val pages = checkNotNull(albums) { "the fake settings have no albums to heart" }
        pages.model(albumId).heart(hearted)
        pages.changed()
    }

    override suspend fun setRatingSystem(
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
    ) {
        unfaked("setRatingSystem")
    }

    /** Every session tells its handle the app's language as it starts, so a fake that refused would fail every session's start. */
    override suspend fun setSortLanguage(tag: String) {}
}
