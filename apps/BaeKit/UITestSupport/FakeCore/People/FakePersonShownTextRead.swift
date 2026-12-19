#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The bio and links a person's page shows, owed once.
    final class FakePersonShownTextRead: PersonShownTextSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonShownText>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            value: BridgePersonShownText
        ) {
            values = PullQueue(
                line: line,
                name: "PersonShownTextSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PersonShownTextSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgePersonShownText {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
