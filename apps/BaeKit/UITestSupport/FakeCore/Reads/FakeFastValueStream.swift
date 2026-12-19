#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A stream that carries the changes a test gives it: a pull waits until
    /// the test gives more or the stream is cancelled.
    public final class FakeFastValueStream: FastValueStream,
        @unchecked Sendable
    {
        private let keys: PullQueue<[BridgeFastValueChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "FastValueStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: FastValueStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        /// Gives the stream `changes`, which the next pull answers.
        public func owe(_ changes: [BridgeFastValueChange]) {
            keys.owe(changes)
        }

        public override func next() async throws -> [BridgeFastValueChange] {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }
#endif
