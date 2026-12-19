#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A transfers stream nothing feeds, which holds nothing: a pull waits until the
    /// stream is cancelled, then answers that it was.
    public final class NoopTransfersFastValueStream: TransfersFastValueStream,
        @unchecked Sendable
    {
        private let keys: PullQueue<[BridgeTransfersFastValueChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "TransfersFastValueStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: TransfersFastValueStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws
            -> [BridgeTransfersFastValueChange]
        {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }
#endif
