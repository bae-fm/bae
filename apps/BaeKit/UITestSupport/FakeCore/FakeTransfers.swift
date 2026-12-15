#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The transfers area of `FakeAppHandle`, whose reads and feeds hand over
    /// nothing.
    public final class FakeTransfers: BridgeTransfers, @unchecked Sendable {
        private let line: OwedAnswers

        public init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeTransfers.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func feedDownloadTransfers() -> TransfersFastValueStream {
            NoopTransfersFastValueStream(line: line)
        }

        public override func subscribeDownloadCounts()
            -> DownloadCountsSubscription
        {
            SilentDownloadCounts(line: line)
        }

        public override func feedOutboxTransfers() -> BridgeOutboxFeeds {
            .streams(
                releases: NoopTransfersFastValueStream(line: line),
                total: NoopTransfersFastValueStream(line: line)
            )
        }
    }
#endif
