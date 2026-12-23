import BaeKit
import BaeKitStore
import Foundation

#if DEBUG
    #if os(macOS)
        extension ImportListHandle {
            /// An import list over fixed, already-ordered `items`, for shots and
            /// tests, on `tab`: the list's view answers the rows on screen with
            /// the items around them under every request, a view or fold opens
            /// at the top and hides nothing, and the list finds a candidate at
            /// its place in `items`.
            public static func fixed(
                items: [BridgeImportListItem],
                tab: BridgeTriageTab,
                extra: LibraryListCount.Extra = .importing(
                    narrowed: nil,
                    tabs: BridgeTriageTabCounts(pending: 0, done: 0, skipped: 0)
                )
            ) -> ImportListHandle {
                let queries = BridgeListQueries<BridgeImportListItem>
                    .fixed(
                        items,
                        answers: UnansweredCount(),
                        extra: extra
                    )
                return ImportListHandle(
                    queries: { _ in queries },
                    summary: {
                        PulledValues<BridgeImportQueueSummary>
                            .fixed(
                                BridgeImportQueueSummary(
                                    hasWatchedFolders: false,
                                    hasGroups: false
                                )
                            )
                    },
                    filterEntries: {
                        PulledValues<[BridgePendingFilterEntry]>.fixed([])
                    },
                    selection: {
                        ImportSelectionQuery(
                            setSelected: { _ in },
                            values: PulledValues<BridgeSelectionSummary>
                                .fixed(
                                    BridgeSelectionSummary(
                                        count: 0,
                                        single: nil,
                                        offers: []
                                    )
                                )
                        )
                    },
                    viewChange: { _, _, _ in
                        BridgeImportListViewChange(opening: .top, left: [])
                    },
                    revealCandidate: { request, key in
                        position(of: key, in: items)
                            .map { position in
                                BridgeImportListReveal.fixed(
                                    from: request,
                                    on: tab,
                                    at: UInt64(position)
                                )
                            }
                    },
                    candidatePosition: { _, key in
                        position(of: key, in: items).map(UInt64.init)
                    },
                    firstIdentifyingCandidate: { _ in nil }
                )
            }

            /// Where the candidate `key` sits in the fixed `items`.
            public static func position(
                of key: Data,
                in items: [BridgeImportListItem]
            ) -> Int? {
                items.firstIndex { item in
                    switch item {
                    case .candidate(_, let row, _):
                        row.candidateKey == key
                    case .invalid(_, let invalid):
                        invalid.candidateKey == key
                    case .groupHeader:
                        false
                    }
                }
            }
        }

        extension BridgeImportListReveal {
            /// What core answers when asked to reveal a candidate that sits in no
            /// group from `request`: the request on `tab` with the text and
            /// Found's filter cleared, and the candidate at `position`. A fixed
            /// list or a test stands in for core with it.
            public static func fixed(
                from request: BridgeImportListRequest,
                on tab: BridgeTriageTab,
                at position: UInt64
            ) -> BridgeImportListReveal {
                var revealed = request
                revealed.view.tab = tab
                revealed.view.filterText = ""
                revealed.view.pendingFilter = .all
                return BridgeImportListReveal(
                    request: revealed,
                    position: position
                )
            }
        }
    #endif
#endif
