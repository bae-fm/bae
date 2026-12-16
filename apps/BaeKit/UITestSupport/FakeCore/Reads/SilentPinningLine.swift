#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The Pinning line, which never changes: a pull waits until it is cancelled.
    public final class SilentPinningLine: PinningLineSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeDownloadQueueActivity?>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "PinningLineSubscription")
            super.init(noHandle: PinningLineSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeDownloadQueueActivity?
        {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
