import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

private struct ReadFailed: Error {}

extension ImportListHandle {
    /// A handle over `items` whose reads are the given stand-ins, and change
    /// nothing otherwise: a view opens at the top and hides nothing, and no
    /// candidate is found.
    public static func stub(
        items: [BridgeImportListItem] = [],
        queries:
            (
                @Sendable (BridgeImportListRequest) -> BridgeListQueries<
                    BridgeImportListItem
                >
            )? = nil,
        viewChange:
            @escaping @Sendable (
                BridgeImportListRequest, BridgeImportListRequest, [Data]
            ) async throws -> BridgeImportListViewChange = { _, _, _ in
                BridgeImportListViewChange(opening: .top, left: [])
            },
        revealCandidate:
            @escaping @Sendable (BridgeImportListRequest, Data) async throws
            -> BridgeImportListReveal? = { _, _ in nil },
        candidatePosition:
            @escaping @Sendable (BridgeImportListRequest, Data) async throws
            -> UInt64? = { _, _ in nil },
        firstIdentifyingCandidate:
            @escaping @Sendable (BridgeImportListOrder) async throws -> Data? =
            {
                _ in nil
            }
    ) -> ImportListHandle {
        let fixed = ImportListHandle.fixed(items: items, tab: .pending)
        return ImportListHandle(
            queries: queries ?? fixed.queries,
            summary: fixed.summary,
            filterEntries: fixed.filterEntries,
            selection: fixed.selection,
            viewChange: viewChange,
            revealCandidate: revealCandidate,
            candidatePosition: candidatePosition,
            firstIdentifyingCandidate: firstIdentifyingCandidate
        )
    }

    /// A handle whose every window read fails.
    static func failing() -> ImportListHandle {
        stub(queries: { _ in
            .failing(ReadFailed(), answers: UnansweredCount())
        })
    }
}
