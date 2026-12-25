#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A transfers stream that carries the changes a test gives it: a pull waits
    /// until the test gives more or the stream is cancelled.
    public final class FakeTransfersFastValueStream: TransfersFastValueStream,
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

        /// Gives the stream `changes`, which the next pull answers.
        public func owe(_ changes: [BridgeTransfersFastValueChange]) {
            keys.owe(changes)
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
