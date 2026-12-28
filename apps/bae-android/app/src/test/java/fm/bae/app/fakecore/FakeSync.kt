package fm.bae.app.fakecore

import kotlinx.coroutines.CompletableDeferred
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_sync.BridgeAccessKeyOutcome
import uniffi.bae_bridge_sync.BridgeCopyReset
import uniffi.bae_bridge_sync.BridgeSaveSyncConfig
import uniffi.bae_bridge_sync.BridgeSetupCancellation
import uniffi.bae_bridge_sync.BridgeStorageSetup
import uniffi.bae_bridge_sync.BridgeStorageSetupRun
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome
import uniffi.bae_bridge_sync.MovingToThisDeviceLineSubscription

/** The bridge handle's sync calls, over the values a test delivers to. */
internal class FakeSync(
    private val line: AnswerLine? = null,
) : EditionFakeSync() {
    /** The sync status the handle answers, which a test delivers to. */
    val syncStatus = FakeSyncStatusSubscription(line)

    val syncIndicator = FakeSyncIndicatorSubscription(line)

    val uploadingLine = FakeUploadingLineSubscription(line)

    /** The Pinning line of the Activity sheet, which the handle answers and a test or the pin state delivers to. */
    val pinningLine = FakePinningLineSubscription(line)

    /** The Downloading metadata line of the Activity sheet, which a test delivers to. */
    val metadataLine = FakeDownloadingMetadataLineSubscription(line)

    /** Whether files wait for unmetered networks, as the handle answers it and a test delivers it. */
    val unmeteredOnly = FakeUnmeteredOnlySubscription(line)

    override fun subscribeSyncStatus() = syncStatus

    override fun subscribeSyncIndicator() = syncIndicator

    override fun subscribeSyncing() = FakeSyncingSubscription(line)

    override fun subscribeUploadingLine() = uploadingLine

    override fun subscribePinningLine() = pinningLine

    override fun subscribeDownloadingMetadataLine() = metadataLine

    override fun subscribeMovingToThisDeviceLine(): MovingToThisDeviceLineSubscription = unfaked("subscribeMovingToThisDeviceLine")

    override fun subscribeUploadsPaused() = FakeUploadsPausedSubscription(line)

    override fun subscribeUnmeteredOnly() = unmeteredOnly

    override fun triggerSync() {}

    override suspend fun cancelReleaseTransition(releaseId: String) {
        unfaked("cancelReleaseTransition")
    }

    override suspend fun getUploadsPaused(): Boolean = unfaked("getUploadsPaused")

    override suspend fun reconnectSync() {
        unfaked("reconnectSync")
    }

    /** How many times the app asked for a sync pass at once. */
    var retriedNow = 0
        private set

    override suspend fun retryNow(): BridgeSyncRetryOutcome {
        retriedNow++
        return BridgeSyncRetryOutcome.Synced
    }

    var accessKeyStorage: FakeRecordedStorageSubscription? = null
    private val keys = mutableListOf<Pair<String, String>>()
    val accessKeyCalls: List<Pair<String, String>> get() = synchronized(keys) { keys.toList() }

    override suspend fun useAccessKey(
        accessKeyId: String,
        secretAccessKey: String,
        cancellation: BridgeCancellation,
    ): BridgeAccessKeyOutcome {
        val storage = accessKeyStorage ?: unfaked("useAccessKey")
        return synchronized(keys) {
            keys += accessKeyId to secretAccessKey
            val before = storage.change { it.copy(access = BridgeMemberAccess.S3AccessKey(accessKeyId)) }
            val replaced = (before.access as? BridgeMemberAccess.S3AccessKey)?.accessKeyId?.takeIf { it != accessKeyId }
            BridgeAccessKeyOutcome.Saved(replaced)
        }
    }

    /**
     * Core's decision that this copy is behind, which a test completes. A session waits for it from its start, and
     * until a test decides it the wait ends only when the session cancels it.
     */
    val copyBehind = CompletableDeferred<BridgeCopyReset>()

    override suspend fun copyReset(): BridgeCopyReset = copyBehind.await()

    override suspend fun retryOutbox() {
        unfaked("retryOutbox")
    }

    override fun cancelStorageSetup(): BridgeSetupCancellation = unfaked("cancelStorageSetup")

    override suspend fun dismissUndoneStorageSetup(operation: Long) {
        unfaked("dismissUndoneStorageSetup")
    }

    private val metering = mutableListOf<Boolean>()
    val unmeteredCalls: List<Boolean> get() = synchronized(metering) { metering.toList() }

    override suspend fun setUnmeteredOnly(unmeteredOnly: Boolean) {
        synchronized(metering) { metering += unmeteredOnly }
        this.unmeteredOnly.pulls.deliver(unmeteredOnly)
    }

    override suspend fun setSyncPaused(paused: Boolean): Unit = unfaked("setSyncPaused")

    override suspend fun saveSyncConfig(
        configData: BridgeSaveSyncConfig,
        setup: BridgeStorageSetupRun?,
    ): BridgeStorageSetup = unfaked("saveSyncConfig")

    override fun newStorageSetupRun(): BridgeStorageSetupRun = unfaked("newStorageSetupRun")
}
