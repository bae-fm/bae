#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A stream nothing feeds, which holds nothing: a pull waits until the
    /// stream is cancelled, then answers that it was.
    public final class NoopFastValueStream: FastValueStream,
        @unchecked Sendable
    {
        private let keys: PullQueue<[BridgeFastValueChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "FastValueStream",
                arguments: .nothing
            )
            super.init(noHandle: FastValueStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [BridgeFastValueChange] {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }
#endif
