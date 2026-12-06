package fm.bae.app.playback

import uniffi.bae_bridge.BridgeRecordedStorage
import uniffi.bae_bridge.BridgeSaving
import uniffi.bae_bridge.RecordedStorageSubscription
import uniffi.bae_bridge.SavingSubscription

/**
 * The bridge handle's settings reads beside the preferences: the recorded storage a test delivers to, and the saving
 * read, which no test fakes.
 */
internal abstract class SettingsFakeAppHandle : PlaylistFakeAppHandle() {
    val recordedStorage = FakeRecordedStorageSubscription()

    override fun subscribeRecordedStorage(): RecordedStorageSubscription = recordedStorage

    override fun subscribeSaving(): SavingSubscription = unfaked("subscribeSaving")

    override suspend fun getSaving(): BridgeSaving = unfaked("getSaving")

    override suspend fun getRecordedStorage(): BridgeRecordedStorage = unfaked("getRecordedStorage")
}
