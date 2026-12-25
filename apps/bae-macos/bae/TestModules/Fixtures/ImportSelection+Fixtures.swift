import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

@testable import MacServices

extension ImportSelectionOperations {
    /// The inert operations with the ones a test watches replaced.
    public static func stub(
        keysBetween:
            @escaping @Sendable (
                BridgeImportListRequest,
                Data,
                Data
            ) async throws -> [Data] = { _, _, _ in [] },
        allKeys:
            @escaping @Sendable (BridgeImportListRequest) async throws -> [Data] =
            { _ in [] },
        releaseBeside:
            @escaping @Sendable (
                BridgeImportListRequest, [Data], UInt64, Bool
            ) async throws -> BridgeImportListRelease? = { _, _, _, _ in nil },
        extendBeside:
            @escaping @Sendable (
                BridgeImportListRequest, [Data], Data?, UInt64, Bool
            ) async throws -> BridgeImportListExtension? = { _, _, _, _, _ in
                nil
            },
        combine:
            @escaping @Sendable (BridgeImportListRequest, [Data]) async throws
            -> Data = { _, _ in
                throw StubError.notImplemented
            },
        separate:
            @escaping @Sendable (BridgeImportListRequest, [Data]) async throws
            -> [Data] = { _, _ in
                throw StubError.notImplemented
            },
        progressStream:
            @escaping @Sendable () -> LatestStream<
                BridgeSelectionActionProgress
            > = { .bulkActionProgress() },
        run:
            @escaping @Sendable (
                BridgeImportListRequest,
                BridgeCandidateAction,
                [Data],
                LatestStream<BridgeSelectionActionProgress>
            ) async throws -> [BridgeSelectionActionFailure] = { _, _, _, _ in
                []
            }
    ) -> ImportSelectionOperations {
        ImportSelectionOperations(
            keysBetween: keysBetween,
            allKeys: allKeys,
            releaseBeside: releaseBeside,
            extendBeside: extendBeside,
            releaseTyped: inert.releaseTyped,
            sourceFolders: inert.sourceFolders,
            combine: combine,
            separate: separate,
            progressStream: progressStream,
            run: run
        )
    }
}

extension ImportSelection {
    /// A selection that acts on nothing, for shots and tests. A failed read
    /// of its keys stops the run.
    public convenience init() {
        self.init(operations: .inert, onError: Self.unexpected)
    }

    private static func unexpected(_ error: any Error) {
        preconditionFailure("the selection failed: \(error)")
    }

    /// A selection over `operations` on a list showing Found, as the sidebar
    /// shows it once it has read its first list.
    public static func onList(
        operations: ImportSelectionOperations = .inert
    ) -> ImportSelection {
        let selection = ImportSelection(
            operations: operations,
            onError: unexpected
        )
        selection.show(
            BridgeImportListRequest(
                view: BridgeImportListView(
                    tab: .pending,
                    filterText: "",
                    pendingFilter: .all,
                    order: .newestFirst
                ),
                folds: .allOpen
            )
        )
        return selection
    }
}
