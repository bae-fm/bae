#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The fake library's stream of the share of a running deletion of the
    /// data from before a reset, which reports none.
    public final class NoopBeforeResetDeletionStream:
        BeforeResetDeletionStream, @unchecked Sendable
    {
        private let keys: PullQueue<[BeforeResetDeletionChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "BeforeResetDeletionStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: BeforeResetDeletionStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [BeforeResetDeletionChange]
        {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }
#endif
