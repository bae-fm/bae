#if DEBUG
    import BaeKit
    import BaeKitStore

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
            FakeLibrarySearchRead(line: line, results: results)
        }
    }

    private final class FakeLibrarySearchRead: LibrarySearchSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let results: [String: BridgeSearchResults]
        private let values: PullQueue<BridgeLibrarySearchSnapshot>
        private var revision: UInt64 = 0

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
            guard let query, let result = results[query] else {
                preconditionFailure(
                    "the test gave no library search answer for \(query ?? "nil")"
                )
            }
            line.record("librarySearch.setQuery", query)
            revision += 1
            values.owe(
                BridgeLibrarySearchSnapshot(
                    query: query,
                    results: result,
                    requestRevision: revision
                )
            )
            return revision
        }

        override func next() async throws -> BridgeLibrarySearchSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
