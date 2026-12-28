import BaeKit
import BaeKitStore
import Foundation

extension WorkHeadSubscription: PulledSubscription {}
extension WorkPartsSubscription: PulledSubscription {}
extension WorkReleasesSubscription: PulledSubscription {}
extension WorkTracksSubscription: PulledSubscription {}
extension WorkSectionsSubscription: PulledSubscription {}

extension KeyedDetailQuery where Id == String, Value == BridgeWorkSummary {
    init(_ subscription: WorkHeadSubscription, unanswered: UnansweredCount?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == [BridgeWorkSummary] {
    init(_ subscription: WorkPartsSubscription, unanswered: UnansweredCount?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery
where Id == String, Value == [BridgeWorkReleaseSummary] {
    init(_ subscription: WorkReleasesSubscription, unanswered: UnansweredCount?)
    {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == [BridgeTrackRow] {
    init(_ subscription: WorkTracksSubscription, unanswered: UnansweredCount?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeWorkSections {
    init(_ subscription: WorkSectionsSubscription, unanswered: UnansweredCount?)
    {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgeLackedWork {
    init(_ subscription: LackedWorkSubscription, unanswered: UnansweredCount?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

/// The reads of a work's page. Each is a live read of its own, named by a
/// work id and pointed at each work the page shows in place. The page of a
/// work the library lacks has one read, named by the work's MusicBrainz id.
public struct WorkPageReads: Sendable {
    /// The work itself.
    public let head: @Sendable () -> DetailQuery<BridgeWorkSummary>
    /// The works that are parts of it.
    public let parts: @Sendable () -> DetailQuery<[BridgeWorkSummary]>
    /// The releases that perform it.
    public let releases: @Sendable () -> DetailQuery<[BridgeWorkReleaseSummary]>
    /// The recordings of it.
    public let tracks: @Sendable () -> DetailQuery<[BridgeTrackRow]>
    /// How many parts, releases and recordings the page lists, which decide
    /// the sections it shows.
    public let sections: @Sendable () -> DetailQuery<BridgeWorkSections>
    /// The page of a work the library lacks, named by its MusicBrainz id.
    public let lackedWork: @Sendable () -> DetailQuery<BridgeLackedWork>
    /// The title of that page, whose read has bae read nothing of the work.
    public let lackedWorkTitle: @Sendable () -> DetailQuery<String>

    public init(
        head: @escaping @Sendable () -> DetailQuery<BridgeWorkSummary> = {
            fatalError("Library work head is not installed")
        },
        parts: @escaping @Sendable () -> DetailQuery<[BridgeWorkSummary]> = {
            fatalError("Library work parts are not installed")
        },
        releases:
            @escaping @Sendable () -> DetailQuery<[BridgeWorkReleaseSummary]> =
            {
                fatalError("Library work releases are not installed")
            },
        tracks: @escaping @Sendable () -> DetailQuery<[BridgeTrackRow]> = {
            fatalError("Library work tracks are not installed")
        },
        sections: @escaping @Sendable () -> DetailQuery<BridgeWorkSections> = {
            fatalError("Library work sections are not installed")
        },
        lackedWork: @escaping @Sendable () -> DetailQuery<BridgeLackedWork> = {
            fatalError("Library lacked works are not installed")
        },
        lackedWorkTitle: @escaping @Sendable () -> DetailQuery<String> = {
            fatalError("Library lacked work titles are not installed")
        }
    ) {
        self.head = head
        self.parts = parts
        self.releases = releases
        self.tracks = tracks
        self.sections = sections
        self.lackedWork = lackedWork
        self.lackedWorkTitle = lackedWorkTitle
    }

    /// The reads of a work's page through `handle`.
    public init(handle: any AppHandleProtocol, unanswered: UnansweredCount?) {
        self.init(
            head: {
                DetailQuery(
                    handle.people().subscribeWorkHead(),
                    unanswered: unanswered
                )
            },
            parts: {
                DetailQuery(
                    handle.people().subscribeWorkParts(),
                    unanswered: unanswered
                )
            },
            releases: {
                DetailQuery(
                    handle.people().subscribeWorkReleases(),
                    unanswered: unanswered
                )
            },
            tracks: {
                DetailQuery(
                    handle.people().subscribeWorkTracks(),
                    unanswered: unanswered
                )
            },
            sections: {
                DetailQuery(
                    handle.people().subscribeWorkSections(),
                    unanswered: unanswered
                )
            },
            lackedWork: {
                DetailQuery(
                    handle.people().subscribeLackedWork(),
                    unanswered: unanswered
                )
            },
            lackedWorkTitle: {
                DetailQuery(
                    handle.people().subscribeLackedWorkTitle(),
                    unanswered: unanswered
                )
            }
        )
    }
}

extension KeyedDetailQuery where Id == String, Value == String {
    init(
        _ subscription: LackedWorkTitleSubscription,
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
