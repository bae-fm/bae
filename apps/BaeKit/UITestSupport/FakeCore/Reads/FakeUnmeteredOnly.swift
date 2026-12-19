#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether pins wait for Wi-Fi, which owes the answer the test gave and
    /// each later one the test hands on.
    public final class FakeUnmeteredOnly: UnmeteredOnlySubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<Bool>

        public init(line: OwedAnswers, unmeteredOnly: Bool) {
            values = PullQueue(
                line: line,
                name: "UnmeteredOnlySubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(unmeteredOnly)
            super.init(noHandle: UnmeteredOnlySubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake core read is made by init(line:unmeteredOnly:)"
            )
        }

        public override func next() async throws -> Bool {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
