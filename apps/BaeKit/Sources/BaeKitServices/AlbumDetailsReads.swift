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
    /// The page of an album the library lacks, named by the id its lists give it.
    public let lackedAlbum: @Sendable () -> DetailQuery<BridgeLackedAlbum>
    /// The title of that page, whose read has bae read nothing of the album.
    public let lackedAlbumTitle: @Sendable () -> DetailQuery<String>

    public init(
        releaseDetails:
            @escaping @Sendable () -> DetailQuery<BridgeReleaseDetails> = {
                fatalError("Library release details are not installed")
            },
        trackCredits:
            @escaping @Sendable () -> DetailQuery<BridgeTrackCredits> = {
                fatalError("Library track credits are not installed")
            },
        lackedAlbum:
            @escaping @Sendable () -> DetailQuery<BridgeLackedAlbum> = {
                fatalError("Library lacked albums are not installed")
            },
        lackedAlbumTitle: @escaping @Sendable () -> DetailQuery<String> = {
            fatalError("Library lacked album titles are not installed")
        }
    ) {
        self.releaseDetails = releaseDetails
        self.trackCredits = trackCredits
        self.lackedAlbum = lackedAlbum
        self.lackedAlbumTitle = lackedAlbumTitle
    }

    /// The reads of `handle`.
    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) {
        self.init(
            releaseDetails: {
                DetailQuery(
                    handle.albums().subscribeReleaseDetails(),
                    unanswered: unanswered
                )
            },
            trackCredits: {
                DetailQuery(
                    handle.albums().subscribeTrackCredits(),
                    unanswered: unanswered
                )
            },
            lackedAlbum: {
                DetailQuery(
                    handle.albums().subscribeLackedAlbum(),
                    unanswered: unanswered
                )
            },
            lackedAlbumTitle: {
                DetailQuery(
                    handle.albums().subscribeLackedAlbumTitle(),
                    unanswered: unanswered
                )
            }
        )
    }
}

extension KeyedDetailQuery
where Id == String, Value == BridgeReleaseDetails {
    init(
        _ subscription: ReleaseDetailsSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeTrackCredits {
    init(_ subscription: TrackCreditsSubscription, unanswered: UnansweredCount?)
    {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeLackedAlbum {
    init(_ subscription: LackedAlbumSubscription, unanswered: UnansweredCount?)
    {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == String {
    init(
        _ subscription: LackedAlbumTitleSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}
