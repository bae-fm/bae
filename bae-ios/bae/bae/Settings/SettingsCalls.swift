import BaeKit
import Foundation

/// The reads and writes of the iPhone's Settings and Pinning screens that
/// BaeKit's shared services don't hold: the library's name and rating
/// systems, whether pins wait for Wi-Fi, what this iPhone keeps, and the
/// pin queue's counts and rows. Each read is live while a screen follows it.
final class SettingsCalls: Sendable, Observable {
    let libraryName: @MainActor @Sendable () -> PulledValues<String>
    let ratingSystems: @MainActor @Sendable () -> PulledValues<BridgeRatingSystems>
    /// Show the ratings of the items with the system, for everyone in the
    /// library. Only an admin can.
    let setRatingSystem: @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void
    let unmeteredOnly: @MainActor @Sendable () -> PulledValues<Bool>
    let setUnmeteredOnly: @Sendable (Bool) async throws -> Void
    let deviceStorage: @MainActor @Sendable () -> PulledValues<BridgeDeviceStorage>
    /// Remove the cached tracks, covers and pictures; pinned releases stay.
    let clearCache: @Sendable () async throws -> Void
    let setCacheLimit: @Sendable (BridgeCacheLimitChoice) async throws -> Void
    /// Remove what a reset left on this iPhone.
    let deleteDataFromBeforeReset: @Sendable () async throws -> Void
    let downloadCounts: @MainActor @Sendable () -> PulledValues<BridgeDownloadCounts>
    /// The pin queue's rows, in the order queued.
    let downloadList: @Sendable () -> BridgeListQueries<BridgeDownloadOp>
    /// Queue every failed pin again.
    let retryDownloads: @Sendable () async throws -> Void

    init(
        libraryName: @escaping @MainActor @Sendable () -> PulledValues<String>,
        ratingSystems: @escaping @MainActor @Sendable () -> PulledValues<BridgeRatingSystems>,
        setRatingSystem:
            @escaping @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void,
        unmeteredOnly: @escaping @MainActor @Sendable () -> PulledValues<Bool>,
        setUnmeteredOnly: @escaping @Sendable (Bool) async throws -> Void,
        deviceStorage: @escaping @MainActor @Sendable () -> PulledValues<BridgeDeviceStorage>,
        clearCache: @escaping @Sendable () async throws -> Void,
        setCacheLimit: @escaping @Sendable (BridgeCacheLimitChoice) async throws -> Void,
        deleteDataFromBeforeReset: @escaping @Sendable () async throws -> Void,
        downloadCounts: @escaping @MainActor @Sendable () -> PulledValues<BridgeDownloadCounts>,
        downloadList: @escaping @Sendable () -> BridgeListQueries<BridgeDownloadOp>,
        retryDownloads: @escaping @Sendable () async throws -> Void
    ) {
        self.libraryName = libraryName
        self.ratingSystems = ratingSystems
        self.setRatingSystem = setRatingSystem
        self.unmeteredOnly = unmeteredOnly
        self.setUnmeteredOnly = setUnmeteredOnly
        self.deviceStorage = deviceStorage
        self.clearCache = clearCache
        self.setCacheLimit = setCacheLimit
        self.deleteDataFromBeforeReset = deleteDataFromBeforeReset
        self.downloadCounts = downloadCounts
        self.downloadList = downloadList
        self.retryDownloads = retryDownloads
    }

    convenience init(handle: AppHandle) {
        self.init(
            libraryName: { PulledValues(handle.subscribeLibraryName()) },
            ratingSystems: { PulledValues(handle.subscribeRatingSystems()) },
            setRatingSystem: { try await handle.setRatingSystem(items: $0, system: $1) },
            unmeteredOnly: { PulledValues(handle.subscribeUnmeteredOnly()) },
            setUnmeteredOnly: { try await handle.setUnmeteredOnly(unmeteredOnly: $0) },
            deviceStorage: { PulledValues(handle.subscribeDeviceStorage()) },
            clearCache: { try await handle.clearCache() },
            setCacheLimit: { try await handle.setCacheLimit(choice: $0) },
            deleteDataFromBeforeReset: { try await handle.deleteDataFromBeforeReset() },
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
            retryDownloads: { try await handle.retryDownloads() }
        )
    }
}
