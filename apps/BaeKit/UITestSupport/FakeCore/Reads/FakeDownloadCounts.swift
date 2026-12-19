#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The queue's counts, which the test hands to each reader.
    public final class FakeDownloadCounts: DownloadCountsSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeDownloadCounts>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "DownloadCountsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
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
