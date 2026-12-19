#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The library's rating systems, which owe the systems the test gave and
    /// each later one the test hands on.
    public final class FakeRatingSystems: RatingSystemsSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeRatingSystems>

        public init(line: OwedAnswers, systems: BridgeRatingSystems?) {
            values = PullQueue(
                line: line,
                name: "RatingSystemsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            if let systems { values.owe(systems) }
            super.init(noHandle: RatingSystemsSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake core read is made by init(line:systems:)"
            )
        }

        public override func next() async throws -> BridgeRatingSystems {
            try await values.next()
        }

        public override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
