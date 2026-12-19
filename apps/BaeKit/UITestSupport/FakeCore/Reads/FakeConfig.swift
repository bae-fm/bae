#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The preferences the test hands to the app.
    public final class FakeConfig: ConfigSubscription, @unchecked Sendable {
        public let values: PullQueue<BridgeConfig>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "ConfigSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: ConfigSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeConfig {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
