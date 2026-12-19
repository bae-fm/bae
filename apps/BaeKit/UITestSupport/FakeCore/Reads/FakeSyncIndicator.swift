#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What the activity indicator shows, a value a test hands the app at a time.
    public final class FakeSyncIndicator: SyncIndicatorSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeSyncIndicator>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "SyncIndicatorSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: SyncIndicatorSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeSyncIndicator {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
