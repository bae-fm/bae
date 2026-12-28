#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The fake library's stream of release saves' shares, which reports no
    /// save.
    public final class NoopReleaseSaveShareStream: ReleaseSaveShareStream,
        @unchecked Sendable
    {
        private let keys: PullQueue<[ReleaseSaveShareChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "ReleaseSaveShareStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: ReleaseSaveShareStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [ReleaseSaveShareChange] {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }
#endif
