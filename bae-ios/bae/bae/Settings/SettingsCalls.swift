import BaeKit
import Foundation

/// The reads and writes of the iPhone's Settings and Pinning screens that
/// BaeKit's shared services don't hold: the library's name and rating
/// systems, whether pins wait for Wi-Fi, and the pin queue's counts and
/// rows. Each read is live while a screen follows it.
final class SettingsCalls: Sendable, Observable {
    let libraryName: @MainActor @Sendable () -> PulledValues<String>
    let ratingSystems: @MainActor @Sendable () -> PulledValues<BridgeRatingSystems>
    /// Show the ratings of the items with the system, for everyone in the
    /// library. Only an admin can.
    let setRatingSystem: @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void
    let unmeteredOnly: @MainActor @Sendable () -> PulledValues<Bool>
    let setUnmeteredOnly: @Sendable (Bool) async throws -> Void
    let downloadCounts: @MainActor @Sendable () -> PulledValues<BridgeDownloadCounts>
    /// The pin queue's rows, in the order queued.
    let downloadList: @Sendable () -> BridgeListQueries<BridgeDownloadOp>
    /// Queue every failed pin again.
    let retryDownloads: @Sendable () async throws -> Void
    /// The Releases page's rows under a filter, by album title.
    let phoneReleases:
        @MainActor @Sendable (BridgePhoneReleaseFilter) -> PulledValues<[BridgePhoneReleaseRow]>
    /// How many releases the Releases page shows under a filter, and their
    /// files' total size.
    let phoneReleaseCounts:
        @MainActor @Sendable (BridgePhoneReleaseFilter) -> PulledValues<BridgePhoneReleaseCounts>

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
        phoneReleases:
            @escaping @MainActor @Sendable (BridgePhoneReleaseFilter)
            -> PulledValues<[BridgePhoneReleaseRow]>,
        phoneReleaseCounts:
            @escaping @MainActor @Sendable (BridgePhoneReleaseFilter)
            -> PulledValues<BridgePhoneReleaseCounts>
    ) {
        self.libraryName = libraryName
        self.ratingSystems = ratingSystems
        self.setRatingSystem = setRatingSystem
        self.unmeteredOnly = unmeteredOnly
        self.setUnmeteredOnly = setUnmeteredOnly
        self.downloadCounts = downloadCounts
        self.downloadList = downloadList
        self.retryDownloads = retryDownloads
        self.phoneReleases = phoneReleases
        self.phoneReleaseCounts = phoneReleaseCounts
    }

    convenience init(handle: AppHandle) {
        self.init(
            libraryName: { PulledValues(handle.subscribeLibraryName()) },
            ratingSystems: { PulledValues(handle.subscribeRatingSystems()) },
            setRatingSystem: { try await handle.setRatingSystem(items: $0, system: $1) },
            unmeteredOnly: { PulledValues(handle.subscribeUnmeteredOnly()) },
            setUnmeteredOnly: { try await handle.setUnmeteredOnly(unmeteredOnly: $0) },
            downloadCounts: { PulledValues(handle.subscribeDownloadCounts()) },
            downloadList: {
                BridgeListQueries(
                    handle: handle,
                    list: .downloads,
                    rows: { rows in
                        guard case .downloads(let ops) = rows else {
                            preconditionFailure("the download list delivered rows of another list")
                        }
                        return ops
                    }
                )
            },
            retryDownloads: { try await handle.retryDownloads() },
            phoneReleases: { filter in
                PulledValues(handle.subscribePhoneReleases(filter: filter))
            },
            phoneReleaseCounts: { filter in
                PulledValues(handle.subscribePhoneReleaseCounts(filter: filter))
            }
        )
    }
}
