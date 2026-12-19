#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The sync status a test hands the app one value, or one failed read, at a
    /// time.
    public final class FakeSyncStatus: SyncStatusSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeSyncStatusSnapshot>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "SyncStatusSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: SyncStatusSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeSyncStatusSnapshot {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
