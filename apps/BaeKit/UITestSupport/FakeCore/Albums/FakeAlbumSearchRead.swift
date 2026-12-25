#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    /// The fake core's album search: the answer for each query, and the reads
    /// that opened.
    final class FakeAlbumSearch: Sendable {
        private let line: OwedAnswers
        private let answers = Recorded<
            [String: Result<[BridgeAlbumSearchResult], BridgeError>]
        >([:])
        private let reads = CallLog<FakeAlbumSearchRead>()

        init(line: OwedAnswers) {
            self.line = line
        }

        func seed(
            _ seeded: [String: Result<[BridgeAlbumSearchResult], BridgeError>]
        ) {
            answers.change { $0 = seeded }
        }

        func publish(
            _ answer: Result<[BridgeAlbumSearchResult], BridgeError>,
            for query: String
        ) {
            answers.change { $0[query] = answer }
            for read in reads.all where read.query == query {
                read.owe(Self.rows(answer))
            }
        }

        func read(
            _ list: BridgePagedList,
            offset: UInt64,
            limit: UInt64
        ) -> FakeAlbumSearchRead {
            line.record("subscribeListPage", "\(list), \(offset), \(limit)")
            let query: String
            switch list {
            case .searchAlbums(let searched): query = searched
            }
            let result: Result<BridgeListRows, any Error>
            if offset == 0, limit == .max, let answer = answers.value[query] {
                result = Self.rows(answer)
            }
            else {
                result = .failure(
                    line.fail(
                        "The fake has no album page for \(query) at \(offset) with limit \(limit)."
                    )
                )
            }
            let read = FakeAlbumSearchRead(
                line: line,
                query: query,
                arguments: .of("\(list), \(offset), \(limit)"),
                result: result
            )
            reads.record(read)
            return read
        }

        private static func rows(
            _ answer: Result<[BridgeAlbumSearchResult], BridgeError>
        ) -> Result<BridgeListRows, any Error> {
            answer.map { BridgeListRows.searchAlbums(rows: $0) }
                .mapError { $0 }
        }
    }

    final class FakeAlbumSearchRead: ListPageSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeListRows>
        /// The words the read searches for.
        let query: String

        init(
            line: OwedAnswers,
            query: String,
            arguments: ReadArguments,
            result: Result<BridgeListRows, any Error>
        ) {
            self.query = query
            values = PullQueue(
                line: line,
                name: "ListPageSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: ListPageSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake album search read needs an answer.")
        }

        func owe(_ result: Result<BridgeListRows, any Error>) {
            values.owe(result)
        }

        override func next() async throws -> BridgeListRows {
            try await values.next()
        }
        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
