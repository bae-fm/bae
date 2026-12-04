package fm.bae.app.playback

import uniffi.bae_bridge.BridgePhoneReleaseFilter
import uniffi.bae_bridge.PhoneReleaseCountsSubscription
import uniffi.bae_bridge.PhoneReleasesSubscription

/** The reads of the Releases page under Storage, which this fake leaves unfaked. */
internal abstract class StorageFakeAppHandle : EditionFakeAppHandle() {
    override fun subscribePhoneReleases(filter: BridgePhoneReleaseFilter): PhoneReleasesSubscription = unfaked("subscribePhoneReleases")

    override fun subscribePhoneReleaseCounts(filter: BridgePhoneReleaseFilter): PhoneReleaseCountsSubscription =
        unfaked("subscribePhoneReleaseCounts")
}
