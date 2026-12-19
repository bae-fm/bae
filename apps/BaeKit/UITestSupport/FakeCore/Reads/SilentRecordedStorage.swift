#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Recorded storage that never changes after the one the service was built
    /// with: a pull waits until the caller cancels it.
    public final class SilentRecordedStorage: RecordedStorageSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeRecordedStorage>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "RecordedStorageSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: RecordedStorageSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeRecordedStorage {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
