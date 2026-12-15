import BaeKit
import BaeKitStore
import Observation

/// The live reads of an album's Details and of a track's Credits: core
/// groups each one's rows into sections, and the apps draw them.
public final class AlbumDetailsReads: Sendable, Observable {
    /// An album's Details, named by a release id.
    public let releaseDetails: @Sendable () -> DetailQuery<BridgeReleaseDetails>
    /// A track's Credits, named by a track id.
    public let trackCredits: @Sendable () -> DetailQuery<BridgeTrackCredits>

    public init(
        releaseDetails:
            @escaping @Sendable () -> DetailQuery<BridgeReleaseDetails> = {
                fatalError("Library release details are not installed")
            },
        trackCredits:
            @escaping @Sendable () -> DetailQuery<BridgeTrackCredits> = {
                fatalError("Library track credits are not installed")
            }
    ) {
        self.releaseDetails = releaseDetails
        self.trackCredits = trackCredits
    }

    /// The reads of `handle`.
    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            releaseDetails: {
                DetailQuery(handle.albums().subscribeReleaseDetails())
            },
            trackCredits: {
                DetailQuery(handle.albums().subscribeTrackCredits())
            }
        )
    }
}

extension KeyedDetailQuery
where Id == String, Value == BridgeReleaseDetails {
    init(_ subscription: ReleaseDetailsSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeTrackCredits {
    init(_ subscription: TrackCreditsSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}
