#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The download queue's counts, which never change: a pull waits until it is
    /// cancelled.
    public final class SilentDownloadCounts: DownloadCountsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeDownloadCounts>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "DownloadCountsSubscription")
            super.init(noHandle: DownloadCountsSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeDownloadCounts {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
