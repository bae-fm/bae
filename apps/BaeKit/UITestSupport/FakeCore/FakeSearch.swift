#if DEBUG
    import BaeKit
    import Foundation

    final class FakeSearch: BridgeSearch, @unchecked Sendable {
        private let line: OwedAnswers
        private let results: [String: BridgeSearchResults]

        init(line: OwedAnswers, results: [String: BridgeSearchResults]) {
            self.line = line
            self.results = results
            super.init(noHandle: BridgeSearch.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake search is made by init(line:results:)")
        }

        override func subscribeLibrarySearch() -> LibrarySearchSubscription {
            line.record("subscribeLibrarySearch")
            return FakeLibrarySearchRead(line: line, results: results)
        }
    }

    private final class FakeLibrarySearchRead: LibrarySearchSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let results: [String: BridgeSearchResults]
        private let values: PullQueue<BridgeLibrarySearchSnapshot>
        private let lock = NSLock()
        private var revision: UInt64?

        private static let empty = BridgeSearchResults(
            albums: [],
            artists: [],
            tracks: [],
            composers: [],
            works: [],
            found: false,
            sectionCounts: .init(
                albums: 0,
                artists: 0,
                tracks: 0,
                composers: 0,
                works: 0
            )
        )

        init(line: OwedAnswers, results: [String: BridgeSearchResults]) {
            self.line = line
            self.results = results
            values = PullQueue(line: line, name: "LibrarySearchSubscription")
            super.init(noHandle: LibrarySearchSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake search read is made by init(line:results:)"
            )
        }

        override func setQuery(query: String?) throws -> UInt64 {
            lock.withLock {
                line.record("librarySearch.setQuery", query ?? "")
                let result =
                    query.map { query in
                        guard let result = results[query] else {
                            preconditionFailure(
                                "The test supplied no library search results for \(query)."
                            )
                        }
                        return result
                    } ?? Self.empty
                let nextRevision = (revision ?? 0) + 1
                revision = nextRevision
                values.owe(
                    .init(
                        query: query,
                        results: result,
                        requestRevision: nextRevision
                    )
                )
                return nextRevision
            }
        }

        override func next() async throws -> BridgeLibrarySearchSnapshot {
            // A query set before the first pull replaces the empty request.
            lock.withLock {
                guard revision == nil else { return }
                revision = 0
                values.owe(
                    .init(query: nil, results: Self.empty, requestRevision: 0)
                )
            }
            return try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
