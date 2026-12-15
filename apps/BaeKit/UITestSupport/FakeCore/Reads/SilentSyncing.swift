#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether sync is syncing, which never changes: a pull waits until it is cancelled.
    public final class SilentSyncing: SyncingSubscription, @unchecked Sendable {
        public let values: PullQueue<BridgeSyncing>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "SyncingSubscription")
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
