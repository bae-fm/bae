#if DEBUG && os(macOS)
    import BaeKit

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
