#if DEBUG
    import BaeKit

    /// The catalogs' combined search answer for an artist picker.
    final class FakeCatalogPeopleRead: CatalogPeopleSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeCatalogPeopleState>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            answers: [Result<BridgeCatalogPeopleState, BridgeError>]
        ) {
            values = PullQueue(
                line: line,
                name: "CatalogPeopleSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            for answer in answers {
                values.owe(answer.mapError { $0 as any Error })
            }
            super.init(noHandle: CatalogPeopleSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake catalog people read needs an answer.")
        }

        override func next() async throws -> BridgeCatalogPeopleState {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
