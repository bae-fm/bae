import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

/// The reads and writes of the iPhone's Settings and Pinning screens that
/// BaeKit's shared services don't hold: the library's name and rating
/// systems, whether pins wait for Wi-Fi, and the pin queue's counts and
/// rows. Each read is live while a screen follows it.
public final class SettingsCalls: Sendable, Observable {
    public let libraryName: @MainActor @Sendable () -> PulledValues<String>
    public let ratingSystems: @MainActor @Sendable () -> PulledValues<BridgeRatingSystems>
    /// Show the ratings of the items with the system, for everyone in the
    /// library. Only an admin can.
    public let setRatingSystem:
        @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void
    public let ratingSaves = RatingSystemSaves()
    public let unmeteredOnly: @MainActor @Sendable () -> PulledValues<Bool>
    public let setUnmeteredOnly: @Sendable (Bool) async throws -> Void
    public let downloadCounts: @MainActor @Sendable () -> PulledValues<BridgeDownloadCounts>
    /// The pin queue's rows, in the order queued.
    public let downloadList: @Sendable () -> BridgeListQueries<BridgeDownloadOp>
    /// Queue every failed pin again.
    public let retryDownloads: @Sendable () async throws -> Void
    /// The Releases page's rows under a filter, by album title, and the
    /// count of them with their files' total size.
    public let phoneReleaseList:
        @Sendable (BridgePhoneReleaseFilter) -> BridgeListQueries<BridgePhoneReleaseRow>

    init(
        libraryName: @escaping @MainActor @Sendable () -> PulledValues<String>,
        ratingSystems: @escaping @MainActor @Sendable () -> PulledValues<BridgeRatingSystems>,
        setRatingSystem:
            @escaping @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void,
        unmeteredOnly: @escaping @MainActor @Sendable () -> PulledValues<Bool>,
        setUnmeteredOnly: @escaping @Sendable (Bool) async throws -> Void,
        downloadCounts: @escaping @MainActor @Sendable () -> PulledValues<BridgeDownloadCounts>,
        downloadList: @escaping @Sendable () -> BridgeListQueries<BridgeDownloadOp>,
        retryDownloads: @escaping @Sendable () async throws -> Void,
        phoneReleaseList:
            @escaping @Sendable (BridgePhoneReleaseFilter)
            -> BridgeListQueries<BridgePhoneReleaseRow>
    ) {
        self.libraryName = libraryName
        self.ratingSystems = ratingSystems
        self.setRatingSystem = setRatingSystem
        self.unmeteredOnly = unmeteredOnly
        self.setUnmeteredOnly = setUnmeteredOnly
        self.downloadCounts = downloadCounts
        self.downloadList = downloadList
        self.retryDownloads = retryDownloads
        self.phoneReleaseList = phoneReleaseList
    }

    convenience init(handle: AppHandle, unanswered: UnansweredCount?) {
        self.init(
            libraryName: {
                PulledValues(handle.settings().subscribeLibraryName(), unanswered: unanswered)
            },
            ratingSystems: {
                PulledValues(handle.settings().subscribeRatingSystems(), unanswered: unanswered)
            },
            setRatingSystem: { try await handle.settings().setRatingSystem(items: $0, system: $1) },
            unmeteredOnly: {
                PulledValues(handle.sync().subscribeUnmeteredOnly(), unanswered: unanswered)
            },
            setUnmeteredOnly: { try await handle.sync().setUnmeteredOnly(unmeteredOnly: $0) },
            downloadCounts: {
                PulledValues(handle.transfers().subscribeDownloadCounts(), unanswered: unanswered)
            },
            downloadList: {
                BridgeListQueries(
                    transfers: handle.transfers(),
                    unanswered: unanswered,
                    list: .downloads,
                    rows: { rows in
                        guard case .downloads(let ops) = rows else {
                            preconditionFailure("the download list delivered rows of another list")
                        }
                        return ops
                    }
                )
            },
            retryDownloads: { try await handle.transfers().retryDownloads() },
            phoneReleaseList: { filter in
                BridgeListQueries(
                    transfers: handle.transfers(),
                    unanswered: unanswered,
                    list: .phoneReleases(filter: filter),
                    rows: { rows in
                        guard case .phoneReleases(let releases) = rows else {
                            preconditionFailure("the release list delivered rows of another list")
                        }
                        return releases
                    }
                )
            }
        )
    }
}
