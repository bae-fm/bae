#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The Syncing changes state the test hands to the Activity sheet.
    public final class FakeSyncing: SyncingSubscription, @unchecked Sendable {
        public let values: PullQueue<BridgeSyncing>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "SyncingSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: SyncingSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeSyncing {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
