import BaeKit
import BaeKitStore
import Foundation

/// The reads of the Storage Manager: its list, the selection of its rows, the
/// releases a Shift-click or Select All selects, and the three queues it
/// shows. The reads of one release's files are `StorageReads`.
public struct StorageManagerReads: Sendable {
    /// The Storage Manager list under one sort, filter and search text.
    public let storageList:
        @Sendable (
            _ sort: BridgeStorageSort, _ filter: BridgeStorageFilter,
            _ search: String
        ) -> BridgeListQueries<BridgeStorageRow>
    /// The rows of the releases selected in the Storage Manager list under
    /// one filter and search text that the list holds.
    public let storageSelection:
        @Sendable (_ filter: BridgeStorageFilter, _ search: String)
            -> StorageSelectionQuery
    /// The releases the Storage Manager list under one sort, filter and
    /// search text shows from one release to another, both included: what a
    /// Shift-click selects.
    public let storageIdsBetween:
        @Sendable (
            _ sort: BridgeStorageSort, _ filter: BridgeStorageFilter,
            _ search: String, _ from: String, _ to: String
        ) async throws -> [String]
    /// Every release the Storage Manager list under one filter and search
    /// text shows: what Select All selects.
    public let storageIds:
        @Sendable (_ filter: BridgeStorageFilter, _ search: String)
            async throws -> [String]
    /// The upload queue the Storage Manager shows: a value while the queue
    /// holds a file.
    public let storageUploadQueue:
        @Sendable () -> PulledValues<BridgeUploadQueueRun?>
    /// The download queue the Storage Manager shows: a value while the queue
    /// holds work.
    public let storageDownloadQueue:
        @Sendable () -> PulledValues<BridgeReleaseQueueRun?>
    /// The export and save queue the Storage Manager shows: a value while
    /// the queue holds work.
    public let storageOutputQueue:
        @Sendable () -> PulledValues<BridgeReleaseQueueRun?>

    public init(
        storageList:
            @escaping @Sendable (
                BridgeStorageSort, BridgeStorageFilter, String
            ) -> BridgeListQueries<BridgeStorageRow> = { _, _, _ in
                fatalError("Library storage list is not installed")
            },
        storageSelection:
            @escaping @Sendable (BridgeStorageFilter, String)
            -> StorageSelectionQuery = { _, _ in
                fatalError("Library storage selection is not installed")
            },
        storageIdsBetween:
            @escaping @Sendable (
                BridgeStorageSort, BridgeStorageFilter, String, String, String
            ) async throws -> [String] = { _, _, _, _, _ in
                throw StubError.notImplemented
            },
        storageIds:
            @escaping @Sendable (BridgeStorageFilter, String) async throws
            -> [String] = { _, _ in throw StubError.notImplemented },
        storageUploadQueue:
            @escaping @Sendable () -> PulledValues<BridgeUploadQueueRun?> = {
                fatalError("Library storage upload queue is not installed")
            },
        storageDownloadQueue:
            @escaping @Sendable () -> PulledValues<BridgeReleaseQueueRun?> = {
                fatalError("Library storage download queue is not installed")
            },
        storageOutputQueue:
            @escaping @Sendable () -> PulledValues<BridgeReleaseQueueRun?> = {
                fatalError("Library storage output queue is not installed")
            }
    ) {
        self.storageList = storageList
        self.storageSelection = storageSelection
        self.storageIdsBetween = storageIdsBetween
        self.storageIds = storageIds
        self.storageUploadQueue = storageUploadQueue
        self.storageDownloadQueue = storageDownloadQueue
        self.storageOutputQueue = storageOutputQueue
    }

    /// The reads of the Storage Manager through `handle`.
    public init(handle: any AppHandleProtocol, unanswered: UnansweredCount?) {
        self.init(
            storageList: { sort, filter, search in
                BridgeListQueries(
                    transfers: handle.transfers(),
                    unanswered: unanswered,
                    list: .storage(sort: sort, filter: filter, search: search),
                    rows: Self.storageRows
                )
            },
            storageSelection: {
                StorageSelectionQuery(
                    handle.transfers()
                        .subscribeStorageSelection(
                            filter: $0,
                            search: $1
                        ),
                    unanswered: unanswered
                )
            },
            storageIdsBetween: {
                try await handle.transfers()
                    .storageIdsBetween(
                        sort: $0,
                        filter: $1,
                        search: $2,
                        from: $3,
                        to: $4
                    )
            },
            storageIds: {
                try await handle.transfers().storageIds(filter: $0, search: $1)
            },
            storageUploadQueue: {
                PulledValues(
                    handle.transfers().subscribeStorageUploadQueue(),
                    unanswered: unanswered
                )
            },
            storageDownloadQueue: {
                PulledValues(
                    handle.transfers().subscribeStorageDownloadQueue(),
                    unanswered: unanswered
                )
            },
            storageOutputQueue: {
                PulledValues(
                    handle.transfers().subscribeStorageOutputQueue(),
                    unanswered: unanswered
                )
            }
        )
    }

    private static func storageRows(
        _ rows: BridgeTransfersListRows
    ) -> [BridgeStorageRow] {
        guard case .storage(let rows) = rows else {
            preconditionFailure(
                "the Storage Manager delivered rows of another list"
            )
        }
        return rows
    }
}
